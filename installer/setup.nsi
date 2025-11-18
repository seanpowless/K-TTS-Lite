; Kemosabe TTS Lite NSIS Installer Script
; Requires NSIS 3.0+

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "WinVer.nsh"

; Installer metadata
!define PRODUCT_NAME "Kemosabe TTS Lite"
!define PRODUCT_VERSION "1.0.0"
!define PRODUCT_PUBLISHER "Kemosabe Technology"
!define PRODUCT_WEB_SITE "https://sovereignmemory.ai"
!define PRODUCT_UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}"
!define PRODUCT_UNINST_ROOT_KEY "HKLM"

; Service configuration
!define SERVICE_NAME "KemosabeTTSLite"
!define SERVICE_DISPLAY_NAME "Kemosabe TTS Lite Service"

Name "${PRODUCT_NAME} ${PRODUCT_VERSION}"
OutFile "KemosabeTTSLite-Setup-${PRODUCT_VERSION}.exe"
InstallDir "$PROGRAMFILES\KemosabeTTSLite"
InstallDirRegKey HKLM "Software\${PRODUCT_NAME}" ""
ShowInstDetails show
ShowUnInstDetails show
RequestExecutionLevel admin

; Interface Settings
!define MUI_ABORTWARNING
!define MUI_ICON "assets\icon.ico"
!define MUI_UNICON "assets\icon.ico"

; Pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Languages
!insertmacro MUI_LANGUAGE "English"

; Version Information
VIProductVersion "1.0.0.0"
VIAddVersionKey "ProductName" "${PRODUCT_NAME}"
VIAddVersionKey "CompanyName" "${PRODUCT_PUBLISHER}"
VIAddVersionKey "FileVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "FileDescription" "${PRODUCT_NAME} Installer"
VIAddVersionKey "LegalCopyright" "© 2024 Kemosabe Technology"

Section "MainSection" SEC01
  SetOutPath "$INSTDIR"
  SetOverwrite on

  ; Check Windows version
  ${If} ${AtLeastWin10}
    DetailPrint "Windows 10/11 detected"
  ${Else}
    MessageBox MB_OK|MB_ICONSTOP "This software requires Windows 10 or later."
    Abort
  ${EndIf}

  ; Install service binary
  File /r "dist\kemosabe-tts-lite.exe"
  File /r "dist\ktts.exe"

  ; Install Python environment
  DetailPrint "Installing Python environment..."
  SetOutPath "$INSTDIR\python"
  File /r "python\*.*"

  ; Create data directories
  CreateDirectory "$APPDATA\KemosabeTTSLite"
  CreateDirectory "$APPDATA\KemosabeTTSLite\logs"
  CreateDirectory "$APPDATA\KemosabeTTSLite\models"

  ; Install default configuration
  SetOutPath "$APPDATA\KemosabeTTSLite"
  File "config\config.json"

  ; Setup Python virtual environment
  DetailPrint "Setting up Python dependencies..."
  nsExec::ExecToLog '"$INSTDIR\python\setup.py"'
  Pop $0
  ${If} $0 != 0
    DetailPrint "Warning: Python setup completed with warnings"
  ${EndIf}

  ; Download models (or extract from installer)
  DetailPrint "Installing TTS models..."
  SetOutPath "$APPDATA\KemosabeTTSLite\models"
  ; TODO: Extract model files or download them
  ; File /r "models\*.*"

  ; Register Windows service
  DetailPrint "Installing Windows service..."
  nsExec::ExecToLog '"$INSTDIR\kemosabe-tts-lite.exe" install'
  Pop $0
  ${If} $0 == 0
    DetailPrint "Service installed successfully"
  ${Else}
    DetailPrint "Warning: Service installation completed with warnings"
  ${EndIf}

  ; Start the service
  DetailPrint "Starting service..."
  nsExec::ExecToLog 'sc start ${SERVICE_NAME}'

  ; Add to PATH
  EnVar::SetHKLM
  EnVar::AddValue "PATH" "$INSTDIR"

SectionEnd

Section -AdditionalIcons
  CreateDirectory "$SMPROGRAMS\${PRODUCT_NAME}"
  CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\Uninstall.lnk" "$INSTDIR\uninst.exe"
  CreateShortCut "$DESKTOP\Kemosabe TTS Lite CLI.lnk" "$INSTDIR\ktts.exe"
SectionEnd

Section -Post
  WriteUninstaller "$INSTDIR\uninst.exe"
  WriteRegStr HKLM "Software\${PRODUCT_NAME}" "" "$INSTDIR"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "DisplayName" "$(^Name)"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "UninstallString" "$INSTDIR\uninst.exe"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "DisplayIcon" "$INSTDIR\kemosabe-tts-lite.exe"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "URLInfoAbout" "${PRODUCT_WEB_SITE}"
  WriteRegStr ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}" "Publisher" "${PRODUCT_PUBLISHER}"
SectionEnd

Function un.onUninstSuccess
  HideWindow
  MessageBox MB_ICONINFORMATION|MB_OK "$(^Name) was successfully removed from your computer."
FunctionEnd

Function un.onInit
  MessageBox MB_ICONQUESTION|MB_YESNO|MB_DEFBUTTON2 "Are you sure you want to completely remove $(^Name) and all of its components?" IDYES +2
  Abort
FunctionEnd

Section Uninstall
  ; Stop the service
  DetailPrint "Stopping service..."
  nsExec::ExecToLog 'sc stop ${SERVICE_NAME}'

  ; Uninstall the service
  DetailPrint "Uninstalling service..."
  nsExec::ExecToLog '"$INSTDIR\kemosabe-tts-lite.exe" uninstall'

  ; Remove files
  Delete "$INSTDIR\kemosabe-tts-lite.exe"
  Delete "$INSTDIR\ktts.exe"
  Delete "$INSTDIR\uninst.exe"

  ; Remove Python environment
  RMDir /r "$INSTDIR\python"

  ; Remove shortcuts
  Delete "$SMPROGRAMS\${PRODUCT_NAME}\Uninstall.lnk"
  Delete "$DESKTOP\Kemosabe TTS Lite CLI.lnk"
  RMDir "$SMPROGRAMS\${PRODUCT_NAME}"

  ; Remove directories
  RMDir "$INSTDIR"

  ; Ask about data
  MessageBox MB_YESNO "Do you want to remove configuration and model files?" IDNO +2
  RMDir /r "$APPDATA\KemosabeTTSLite"

  ; Remove registry keys
  DeleteRegKey ${PRODUCT_UNINST_ROOT_KEY} "${PRODUCT_UNINST_KEY}"
  DeleteRegKey HKLM "Software\${PRODUCT_NAME}"

  ; Remove from PATH
  EnVar::SetHKLM
  EnVar::DeleteValue "PATH" "$INSTDIR"

  SetAutoClose true
SectionEnd
