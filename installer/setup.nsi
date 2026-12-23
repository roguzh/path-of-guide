; Per-user installer: no admin rights. Build: makensis -DSOURCE=<folder> -DOUT=<exe> setup.nsi
Unicode true
!include "MUI2.nsh"
Name "Path of Guide"
OutFile "${OUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Path of Guide"
SetCompressor /SOLID lzma
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\PathOfGuide"
!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\path-of-guide.exe"
!define MUI_FINISHPAGE_TEXT "In game, point at an item and press Ctrl+C to check it.$\r$\nAlt+G shows or hides the overlay."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section
  nsExec::Exec 'taskkill /F /IM path-of-guide.exe'
  SetOutPath "$INSTDIR"
  File /r "${SOURCE}\*"
  CreateShortcut "$SMPROGRAMS\Path of Guide.lnk" "$INSTDIR\path-of-guide.exe"
  CreateShortcut "$DESKTOP\Path of Guide.lnk" "$INSTDIR\path-of-guide.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Path of Guide"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\path-of-guide.exe"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /F /IM path-of-guide.exe'
  Delete "$SMPROGRAMS\Path of Guide.lnk"
  Delete "$DESKTOP\Path of Guide.lnk"
  RMDir /r "$INSTDIR\pob"
  RMDir /r "$INSTDIR\knowledge"
  Delete "$INSTDIR\path-of-guide.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL}"
SectionEnd
