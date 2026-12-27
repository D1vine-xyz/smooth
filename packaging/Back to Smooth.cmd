@echo off
setlocal
set "SMOOTH_HOME="
set "original=%LOCALAPPDATA%\Programs\Smooth\smooth.exe"
if not exist "%original%" exit /b 1
if exist "%~dp0Smooth-Lixus.exe" start "" /wait "%~dp0Smooth-Lixus.exe" --quit
start "" "%original%"
