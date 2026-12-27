# Smooth Lixus

Bản tùy chỉnh cho Windows 11 x64, dựa trên Smooth 0.6.0. Chỉ chạy một bản thay taskbar tại một thời điểm.

## Chạy bản đóng gói

1. Giải nén cả thư mục vào một vị trí cố định. Chạy **Start Lixus.cmd**. Lần đầu, trình mở tạo cấu hình tiếng Việt, yêu cầu bản Smooth cũ thoát rồi chạy bản riêng. Không cần quyền quản trị.
2. Mở **Cài đặt** để sắp xếp các mục trên thanh. Có thể chuyển Liquid Glass về chế độ mờ nếu GPU tải cao. Dữ liệu nằm ở `%LOCALAPPDATA%\SmoothLixus`. Lịch iCal, việc cần làm và clipboard của bản gốc không được nhập tự động. Lịch iCal chỉ đọc. Giữ kín file config.toml nếu đã thêm lịch.
3. Chạy **Back to Smooth.cmd** để đóng bản riêng và mở lại bản gốc tại `%LOCALAPPDATA%\Programs\Smooth\smooth.exe`. Cả hai lệnh đều không thay đổi mục khởi động cùng Windows. Nếu gặp lỗi thanh tác vụ, chạy `Smooth-Lixus.exe --restore`.

## Tính năng

- **Thông báo** có vùng riêng. Có thể tắt tùy chọn ẩn biểu ngữ Windows. Bộ lọc nhận diện cửa sổ thông báo bằng đặc điểm của Windows nên tùy bản Windows vẫn có thể thấy banner trùng.
- **Trợ lý AI** hiển thị tối đa sáu phiên trên bảng, ưu tiên các phiên đang chạy. Khi bật mục này hoặc popup tác vụ, Smooth đọc chỉ mục SQLite cục bộ và tối đa 256 KiB cuối của mỗi nhật ký Codex được chọn, cùng trạng thái các phiên Antigravity. Phiên ngắn có thể kết thúc giữa hai lần kiểm tra. Trạng thái kết thúc không đảm bảo tác vụ thành công.
- Bấm phiên Codex để mở qua giao thức codex:// nếu máy có đăng ký. Với thông báo gốc từ Codex, tiêu đề phải khớp duy nhất. Bấm Antigravity mở ứng dụng nếu tìm thấy. Phiên CLI không thể khôi phục terminal từ đây.
- **Thông báo tác vụ AI** mặc định tắt để tránh báo hai lần nếu đã có chương trình báo việc riêng. Bật trong phần Thông báo nếu không dùng chương trình đó. Không chạy thêm lượt AI.
- **Hạn mức AI** gọi `agy usage --json` theo chu kỳ khi bật Antigravity. Lệnh này có thể kết nối dịch vụ tài khoản. GPU và nhiệt độ phụ thuộc trình điều khiển.
- **Claude Code** hỗ trợ hook tùy chọn. Dùng lệnh `"C:\path\Smooth-Lixus.exe" --claude-event` trong hook dạng command cho UserPromptSubmit, PermissionRequest, PostToolUse, Stop và SessionEnd. Thay đường dẫn bằng vị trí thực. Hook đọc JSON qua stdin, chỉ lưu thời điểm, tên thư mục và loại sự kiện theo UUID phiên. Duyệt quyền trong terminal. Bản này không tự sửa cấu hình Claude.
- Cấu hình mẫu tắt lưu clipboard và kiểm tra cập nhật. Chạy trực tiếp file exe khi chưa tạo cấu hình sẽ dùng các mặc định cơ bản. Lệnh `--lixus` không ghi đè hồ sơ đã có.

## Source and licensing

GPL-3.0-only for the application. See LICENSE and the bundled component licenses. Build with Rust on Windows using `cargo build --profile fast --locked`. Copy target/fast/smooth.exe as Smooth-Lixus.exe beside both launchers. Run `cargo test --workspace --profile fast --locked`. Preview the panel with demo data using `Smooth-Lixus.exe --render sessions preview.png vi`.

Source: https://github.com/LixusThinh/smooth/tree/lixus/windows

Based on fursonek/smooth f8599a8. Includes adapted work by MMETehrani (notifications, PR 652 and smooth-pro 3c70861), Querido-Fue (notification targets, 0b78650), X1nDi (GPU, PR 286), Marwanelh (Antigravity usage, PR 403), and 123gg456atonix (Liquid Glass renderer from PR 751). The optional Claude event adapter is an independent status-only implementation inspired by aquirozdev/smooth. Vietnamese and iCal support originate upstream.
