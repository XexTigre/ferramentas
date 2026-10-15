@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Install-ReviewLabTools.ps1"
exit /b %errorlevel%
