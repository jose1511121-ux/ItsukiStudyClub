; Itsuki Study Club - Desktop installer (per-user, no admin required)
; Simple English wizard: Welcome -> Install -> Finish.
Unicode True
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!define APP_NAME     "Itsuki Study Club"
!define APP_ID       "ItsukiStudyClub"
!define APP_EXE      "ItsukiStudyClub.exe"
!define APP_VERSION  "1.0.6"
!define APP_PUBLISHER "Itsuki Study Club"
!define APP_URL      "https://itsukistudyclub.com/"
!define UNINST_KEY   "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_ID}"
!define WEBVIEW2_KEY "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!define WEBVIEW2_URL "https://go.microsoft.com/fwlink/p/?LinkId=2124703"

Name "${APP_NAME}"
OutFile "..\dist\ItsukiStudyClub-Setup-${APP_VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\Itsuki Study Club"
InstallDirRegKey HKCU "Software\${APP_ID}" "InstallDir"
RequestExecutionLevel user
ShowInstDetails show
ShowUninstDetails show

VIProductVersion "1.0.6.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "FileDescription" "${APP_NAME} Setup"
VIAddVersionKey "FileVersion" "1.0.6.0"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "LegalCopyright" "${APP_PUBLISHER}"

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Welcome to ${APP_NAME} ${APP_VERSION}"
!define MUI_WELCOMEPAGE_TEXT "A small, lightweight desktop window for itsukistudyclub.com.$\r$\n$\r$\nThis is an unofficial, fan-made app built with AI assistance. It does not copy or re-host any content: the official website, sign-in, plans and payments all run inside the window, exactly as on the site.$\r$\n$\r$\nIt installs for the current user only (no administrator rights needed) and takes less than 2 MB of disk space.$\r$\n$\r$\nClick Next to install."
!define MUI_FINISHPAGE_TITLE "Installation complete"
!define MUI_FINISHPAGE_TEXT "${APP_NAME} ${APP_VERSION} has been installed on your computer.$\r$\n$\r$\nShortcuts were added to your Desktop and Start Menu. You can uninstall it at any time from Settings > Apps."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME} now"
!define MUI_FINISHPAGE_LINK "Visit itsukistudyclub.com"
!define MUI_FINISHPAGE_LINK_LOCATION "${APP_URL}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ; Close the app if it is running so files can be replaced.
  nsExec::Exec 'taskkill /IM "${APP_EXE}" /F'
  Pop $0

  ; WebView2 Runtime is required (preinstalled on Windows 11 and most Windows 10).
  ReadRegStr $1 HKLM "${WEBVIEW2_KEY}" "pv"
  ReadRegStr $2 HKCU "${WEBVIEW2_KEY}" "pv"
  ${If} $1 == ""
  ${AndIf} $2 == ""
    MessageBox MB_YESNO|MB_ICONQUESTION \
      "Microsoft Edge WebView2 Runtime is not installed.$\r$\n$\r$\nIt is required to display the app and it is free.$\r$\nDo you want to download it now? (Then run this installer again.)" \
      IDNO +2
    ExecShell "open" "${WEBVIEW2_URL}"
    Abort "Please install Microsoft Edge WebView2 Runtime and run the installer again."
  ${EndIf}
FunctionEnd

Section "Itsuki Study Club" SecMain
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "..\dist\${APP_EXE}"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  ; Remove the uninstall shortcut name used by older (Spanish) installers.
  Delete "$SMPROGRAMS\${APP_NAME}\Desinstalar ${APP_NAME}.lnk"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0

  WriteRegStr HKCU "Software\${APP_ID}" "InstallDir" "$INSTDIR"

  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINST_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE},0"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINST_KEY}" "EstimatedSize" "$0"
SectionEnd

Function un.onInit
  nsExec::Exec 'taskkill /IM "${APP_EXE}" /F'
  Pop $0
FunctionEnd

Section "Uninstall"
  SetShellVarContext current

  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Desinstalar ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "Software\${APP_ID}"

  ; User data (cookies, session, window settings) is optional to remove.
  IfFileExists "$LOCALAPPDATA\${APP_ID}\*.*" 0 done
  IfSilent done
    MessageBox MB_YESNO|MB_ICONQUESTION \
      "Do you also want to remove your local ${APP_NAME} data?$\r$\n$\r$\n(Sign-in session, window preferences and cache. Your account on the website is not affected.)" \
      IDYES removeData IDNO done
  removeData:
    RMDir /r "$LOCALAPPDATA\${APP_ID}"
  done:
SectionEnd
