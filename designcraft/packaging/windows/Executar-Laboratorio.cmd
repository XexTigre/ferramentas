@echo off
setlocal
set "POPPLER_BIN=%LOCALAPPDATA%\DesignCraft-PTBR-MVP-Tools\poppler-26.09.0\Library\bin"
if not exist "%POPPLER_BIN%\pdfinfo.exe" goto missing_tools
if not exist "%POPPLER_BIN%\pdftotext.exe" goto missing_tools
if not exist "%POPPLER_BIN%\pdftoppm.exe" goto missing_tools
set "PATH=%POPPLER_BIN%;%PATH%"
"%~dp0designcraft-review-lab.exe" %*
exit /b %errorlevel%

:missing_tools
echo Ferramentas PDF nao encontradas. Execute Instalar-Ferramentas-Laboratorio.cmd.
exit /b 2
