@echo off
setlocal
set "SMOOTH_HOME="
set "SMOOTH_TEST="
set "fork=%~dp0Smooth-Lixus.exe"
set "original=%LOCALAPPDATA%\Programs\Smooth\smooth.exe"
if not exist "%fork%" exit /b 1
if not exist "%LOCALAPPDATA%\SmoothLixus\config.toml" (
    start "" /wait "%fork%" --lixus
    if not exist "%LOCALAPPDATA%\SmoothLixus\config.toml" exit /b 1
)
if exist "%original%" start "" /wait "%original%" --quit
start "" "%fork%"
