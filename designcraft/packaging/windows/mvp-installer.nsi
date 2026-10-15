; Use the standard x86 Unicode installer stub shipped by upstream NSIS.
; The application payload remains x64; reject 32-bit Windows before installation.
Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!ifndef INPUT_DIR
  !error "Defina INPUT_DIR com a pasta dos binarios portateis"
!endif
!ifndef OUTPUT_FILE
  !error "Defina OUTPUT_FILE com o caminho do instalador"
!endif
Name "DesignCraft PT-BR MVP"
OutFile "${OUTPUT_FILE}"
InstallDir "$LOCALAPPDATA\DesignCraft-PTBR-MVP"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "Este aplicativo requer Windows 64 bits."
    Abort
  ${EndIf}
FunctionEnd

Section "DesignCraft"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${INPUT_DIR}\designcraft.exe"
  File "${INPUT_DIR}\designcraft-cli.exe"
  File "${INPUT_DIR}\designcraft-review-lab.exe"
  File "${INPUT_DIR}\Iniciar-DesignCraft.cmd"
  File "${INPUT_DIR}\LEIA-ME.txt"
  File "${INPUT_DIR}\LICENSE-MIT"
  File "${INPUT_DIR}\LICENSE-APACHE"
  File "${INPUT_DIR}\SHA256SUMS.txt"
  File "${INPUT_DIR}\NOTICE"
  File "${INPUT_DIR}\ASSETS.md"
  File /r "${INPUT_DIR}\assets\*"
  File /r "${INPUT_DIR}\docs\*"
  CreateShortcut "$SMPROGRAMS\DesignCraft-PTBR-MVP.lnk" "$INSTDIR\Iniciar-DesignCraft.cmd" "" "$INSTDIR\designcraft.exe"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DesignCraft-PTBR-MVP" "DisplayName" "DesignCraft PT-BR MVP"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DesignCraft-PTBR-MVP" "UninstallString" '$\\"$INSTDIR\Desinstalar.exe$\\"'
SectionEnd
Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\DesignCraft-PTBR-MVP.lnk"
  Delete "$INSTDIR\designcraft.exe"
  Delete "$INSTDIR\designcraft-cli.exe"
  Delete "$INSTDIR\designcraft-review-lab.exe"
  Delete "$INSTDIR\Iniciar-DesignCraft.cmd"
  Delete "$INSTDIR\LEIA-ME.txt"
  Delete "$INSTDIR\LICENSE-MIT"
  Delete "$INSTDIR\LICENSE-APACHE"
  Delete "$INSTDIR\SHA256SUMS.txt"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\ASSETS.md"
  Delete "$INSTDIR\assets\app-icon\LICENSE.txt"
  Delete "$INSTDIR\docs\brand\LICENSE-brand.txt"
  Delete "$INSTDIR\assets\fonts\OFL-SourceSans3.txt"
  Delete "$INSTDIR\assets\fonts\OFL-Inter.txt"
  Delete "$INSTDIR\assets\fonts\OFL-JetBrainsMono.txt"
  Delete "$INSTDIR\assets\fonts\OFL-SourceSerif4.txt"
  RMDir "$INSTDIR\assets\fonts"
  RMDir "$INSTDIR\assets\app-icon"
  RMDir "$INSTDIR\assets"
  RMDir "$INSTDIR\docs\brand"
  RMDir "$INSTDIR\docs"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DesignCraft-PTBR-MVP"
SectionEnd