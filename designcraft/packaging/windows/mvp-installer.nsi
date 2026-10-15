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
!ifndef PAYLOAD_INCLUDE
  !error "Defina PAYLOAD_INCLUDE com o manifesto gerado do pacote"
!endif
!ifndef APP_VERSION
  !error "Defina APP_VERSION a partir do manifesto da compilação"
!endif
!include "${PAYLOAD_INCLUDE}"
Name "DesignCraft PT-BR MVP Candidato"
OutFile "${OUTPUT_FILE}"
InstallDir "$LOCALAPPDATA\DesignCraft-PTBR-MVP-Candidato"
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
  !insertmacro InstallPayload
  CreateShortcut "$SMPROGRAMS\DesignCraft-PTBR-MVP-Candidato.lnk" "$INSTDIR\Iniciar-DesignCraft.cmd" "" "$INSTDIR\designcraft.exe"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DesignCraft-PTBR-MVP-Candidato" "DisplayName" "DesignCraft PT-BR MVP Candidato"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DesignCraft-PTBR-MVP-Candidato" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DesignCraft-PTBR-MVP-Candidato" "UninstallString" "$\"$INSTDIR\Desinstalar.exe$\""
SectionEnd
Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\DesignCraft-PTBR-MVP-Candidato.lnk"
  !insertmacro UninstallPayload
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DesignCraft-PTBR-MVP-Candidato"
SectionEnd
