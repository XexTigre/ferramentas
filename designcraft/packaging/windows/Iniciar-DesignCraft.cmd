@echo off
setlocal
set "DESIGNCRAFT_PROPOSALS=1"
start "DesignCraft" /D "%~dp0" "%~dp0designcraft.exe" %*
