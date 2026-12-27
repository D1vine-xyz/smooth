//! A local, read-only view of recent sessions. Do not retain prompts or answers.
use smooth_core::agents::{Agent, Phase};
use smooth_platform::sqlite::Db;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub fn uuid(s: &str) -> bool {
    s.len() == 36 && s.bytes().enumerate().all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { c == b'-' } else { c.is_ascii_hexdigit() })
}

fn tail(path: &Path) -> Option<(String, Phase)> {
    let mut f = std::fs::File::open(path).ok()?;
    let size = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(size.saturating_sub(256 * 1024))).ok()?;
    let mut buf = Vec::new();
    f.take(256 * 1024).read_to_end(&mut buf).ok()?;
    parse(&buf)
}

fn parse(buf: &[u8]) -> Option<(String, Phase)> {
    for line in buf.rsplit(|b| *b == b'\n') {
        if !line.starts_with(b"{") || !line.windows(6).take(160).any(|b| b == b"\x22task_" || b == b"\x22turn_") {
            continue;
        }
        let Ok(o) = serde_json::from_slice::<serde_json::Value>(line) else { continue };
        if o["type"] != "event_msg" {
            continue;
        }
        let p = &o["payload"];
        let phase = match p["type"].as_str() {
            Some("task_started") => Phase::Working,
            Some("task_complete") => Phase::Done,
            Some("turn_aborted") => Phase::Idle,
            _ => continue,
        };
        return Some((p["turn_id"].as_str()?.to_owned(), phase));
    }
    None
}

pub fn read(root: Option<PathBuf>) -> Vec<Agent> {
    let mut result = vec![];
    if let Some(root) = root {
        let rows = Db::open(&root.join("state_5.sqlite")).and_then(|d| {
            d.rows(
                c"SELECT id,originator,cwd,rollout_path,updated_at FROM threads WHERE archived=0 AND source IN ('cli','exec','vscode','appServer','app_server') ORDER BY updated_at DESC LIMIT 12",
                0,
            )
        });
        for r in rows.into_iter().flatten() {
            let [id, origin, cwd, path, time] = r.as_slice() else { continue };
            let file = Path::new(path);
            if !uuid(id) || !file.starts_with(root.join("sessions")) || file.components().any(|x| x == std::path::Component::ParentDir) || !path.ends_with(".jsonl") {
                continue;
            }
            let Some((run, phase)) = tail(file) else { continue };
            if phase == Phase::Idle {
                continue;
            }
            let title = if origin.to_lowercase().contains("desktop") { "Codex Desktop" } else { "Codex CLI" };
            let project = Path::new(cwd).file_name().unwrap_or_default().to_string_lossy().into_owned();
            result.push((time.parse::<i64>().unwrap_or_default(), Agent { id: format!("codex:{id}"), title: title.into(), project, run, phase }));
        }
    }
    if let Some(home) = std::env::var_os("USERPROFILE") {
        for (folder, title) in [("antigravity", "Antigravity Desktop"), ("antigravity-cli", "Antigravity CLI")] {
            let db = PathBuf::from(&home).join(".gemini").join(folder).join("conversation_summaries.db");
            let rows=Db::open(&db).and_then(|d|d.rows(c"SELECT conversation_id,status,not_fully_idle,last_user_input_time,strftime('%s',last_modified_time),source FROM conversation_summaries WHERE nesting_depth=0 AND parent_conversation_id='' AND killed=0 ORDER BY last_modified_time DESC LIMIT 12",0));
            for r in rows.into_iter().flatten() {
                let [id, status, busy, run, time, source] = r.as_slice() else { continue };
                if !uuid(id) || folder == "antigravity" && source.ends_with("_CLI") {
                    continue;
                }
                let phase = if status == "CASCADE_RUN_STATUS_IDLE" && busy == "0" { Phase::Done } else { Phase::Working };
                result.push((time.parse().unwrap_or_default(), Agent { id: format!("agy:{id}"), title: title.into(), project: id[..8].into(), run: run.clone(), phase }));
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(smooth_platform::util::data_dir().join("claude-events")) {
        for entry in entries.flatten().take(100) {
            let path = entry.path();
            let Some(id) = path.file_stem().and_then(|s| s.to_str()).filter(|s| uuid(s)) else { continue };
            let Ok(bytes) = std::fs::read(&path) else { continue };
            let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) else { continue };
            let at = v["at"].as_i64().unwrap_or_default();
            if smooth_platform::util::now().abs_diff(at) > 86400 {
                continue;
            }
            let Some(phase) = v["event"].as_str().and_then(claude_phase) else { continue };
            result.push((at, Agent { id: format!("claude:{id}"), title: "Claude Code".into(), project: v["project"].as_str().unwrap_or_default().into(), run: at.to_string(), phase }));
        }
    }
    result.sort_by_key(|(t, a)| (a.phase != Phase::Working, std::cmp::Reverse(*t)));
    result.into_iter().map(|(_, a)| a).collect()
}

#[test]
fn events_only() {
    let records = br#"{"type":"event_msg","payload":{"type":"task_started","turn_id":"a"}}
{"type":"event_msg","payload":{"type":"task_complete","turn_id":"a"}}
{"type":"message","payload":{"type":"task_started","turn_id":"b"}}
{"type":"event_msg""#;
    assert_eq!(parse(records), Some(("a".to_owned(), Phase::Done)));
    assert_eq!(parse(records.split(|b| *b == b'\n').next().unwrap()).unwrap().1, Phase::Working);
    assert!(!uuid("codex://threads/bad"));
    assert!(uuid("12345678-1111-2222-3333-abcdef123456"));
}

#[test]
#[ignore = "Requires local Codex and Antigravity databases"]
fn local_sessions() {
    let root = PathBuf::from(std::env::var_os("USERPROFILE").unwrap()).join(".codex");
    let items = read(Some(root));
    for title in ["Codex Desktop", "Antigravity Desktop", "Antigravity CLI"] {
        assert!(items.iter().any(|a| a.title == title), "Missing {title}");
    }
}

fn claude_phase(event: &str) -> Option<Phase> {
    match event {
        "UserPromptSubmit" | "PreToolUse" | "PostToolUse" => Some(Phase::Working),
        "PermissionRequest" => Some(Phase::Approval),
        "Stop" => Some(Phase::Done),
        _ => None,
    }
}

/// Optional command hook. Never write the prompt, tool arguments or a permission response.
pub fn claude_event() {
    let Ok(v) = serde_json::from_reader::<_, serde_json::Value>(std::io::stdin().lock().take(1 << 20)) else { return };
    let Some(id) = v["session_id"].as_str().filter(|s| uuid(s)) else { return };
    let Some(event) = v["hook_event_name"].as_str() else { return };
    let dir = smooth_platform::util::data_dir().join("claude-events");
    let path = dir.join(format!("{id}.json"));
    if event == "SessionEnd" {
        let _ = std::fs::remove_file(path);
        return;
    }
    if claude_phase(event).is_none() {
        return;
    }
    let project = Path::new(v["cwd"].as_str().unwrap_or_default()).file_name().unwrap_or_default().to_string_lossy();
    let state = serde_json::json!({"at":smooth_platform::util::now(),"project":project,"event":event});
    if std::fs::create_dir_all(dir).is_ok() {
        let _ = smooth_core::store::write_atomic(&path, state.to_string().as_bytes());
    }
}

#[test]
fn claude_transitions() {
    assert_eq!(claude_phase("PermissionRequest"), Some(Phase::Approval));
    assert_eq!(claude_phase("Stop"), Some(Phase::Done));
    assert_eq!(claude_phase("other"), None);
}
