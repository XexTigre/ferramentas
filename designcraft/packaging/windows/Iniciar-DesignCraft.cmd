@echo off
setlocal
set "DESIGNCRAFT_CONFIG_DIR=%APPDATA%\DesignCraft-PTBR-MVP-Candidato"
set "DESIGNCRAFT_PROPOSALS=1"
start "DesignCraft" /D "%~dp0" "%~dp0designcraft.exe" %*
