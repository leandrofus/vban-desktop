!include "MUI2.nsh"
!include "x64.nsh"

!ifndef VERSION
  !define VERSION "0.2.0"
!endif
!ifndef OUTFILE
  !define OUTFILE "vban-desktop-setup.exe"
!endif

!define APP_NAME "VBAN Desktop"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\VBANDesktop"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${APP_NAME} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\${APP_NAME}"
InstallDirRegKey HKLM "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel admin
Unicode True

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\vban-tray.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "--minimized"
!define MUI_FINISHPAGE_RUN_TEXT "Iniciar ${APP_NAME} en segundo plano ahora"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "${APP_NAME} requiere Windows de 64 bits."
    Abort
  ${EndIf}
  SetRegView 64
FunctionEnd

Section "Instalar" SecInstall
  SetOutPath "$INSTDIR"

  ; Stop any previous instance cleanly before replacing binaries.
  nsExec::ExecToLog 'taskkill /F /IM vban-tray.exe'
  nsExec::ExecToLog 'taskkill /F /IM vband.exe'

  File "..\..\target\release\vband.exe"
  File "..\..\target\release\vban-tray.exe"
  File "..\..\README.md"

  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Start Menu shortcuts
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\vban-tray.exe"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\Desinstalar ${APP_NAME}.lnk" "$INSTDIR\uninstall.exe"

  ; Auto-start at user logon (runs vban-tray + vband silently in the background)
  WriteRegStr HKLM "${RUN_KEY}" "${APP_NAME}" '"$INSTDIR\vban-tray.exe" --minimized'

  ; Allow VBAN UDP port 6980 in Windows Firewall
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="${APP_NAME} (UDP 6980)"'
  nsExec::ExecToLog 'netsh advfirewall firewall add rule name="${APP_NAME} (UDP 6980)" dir=in action=allow protocol=UDP localport=6980'

  ; Add/Remove Programs registration
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "Publisher" "VBAN Desktop"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKLM "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKLM "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINSTALL_KEY}" "NoRepair" 1

  ; If running silently (/S), start immediately in background since the finish page is skipped.
  IfSilent 0 +2
    Exec '"$INSTDIR\vban-tray.exe" --minimized'
SectionEnd

Function un.onInit
  SetRegView 64
FunctionEnd

Section "Uninstall"
  nsExec::ExecToLog 'taskkill /F /IM vban-tray.exe'
  nsExec::ExecToLog 'taskkill /F /IM vband.exe'
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="${APP_NAME} (UDP 6980)"'

  DeleteRegValue HKLM "${RUN_KEY}" "${APP_NAME}"
  DeleteRegKey HKLM "${UNINSTALL_KEY}"

  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Desinstalar ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  Delete "$INSTDIR\vband.exe"
  Delete "$INSTDIR\vban-tray.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
