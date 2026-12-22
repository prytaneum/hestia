!ifndef VERSION
  !error "pass /DVERSION=<version>"
!endif
!ifndef BINDIR
  !error "pass /DBINDIR=<directory holding hestia.exe and hestiad.exe>"
!endif
!ifndef OUTFILE
  !error "pass /DOUTFILE=<installer path>"
!endif

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel user

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "Sections.nsh"
!include "FileFunc.nsh"
!include "WinMessages.nsh"
!include "WordFunc.nsh"
!include "StrFunc.nsh"
${StrLoc}

!define PRODUCT "Hestia Server"
!define PUBLISHER "Prytaneum"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\HestiaServer"
!define APPPATHKEY "Software\Microsoft\Windows\CurrentVersion\App Paths\hestiad.exe"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define RUNVALUE "hestiad"

Var RestartDaemon

Name "${PRODUCT}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\${PRODUCT}"
InstallDirRegKey HKCU "${UNINSTKEY}" "InstallLocation"

!define MUI_ICON "${__FILEDIR__}\..\..\crates\desktop\icons\icon.ico"
!define MUI_UNICON "${__FILEDIR__}\..\..\crates\desktop\icons\icon.ico"

!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

InstType "Command line and daemon"
InstType "Command line only"

Section "Command line (required)" SecCli
  SectionIn 1 2 RO
  SetOutPath "$INSTDIR"
  Call StopDaemon
  File "${BINDIR}\hestia.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  WriteRegStr HKCU "${UNINSTKEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayIcon" "$INSTDIR\hestia.exe"
  WriteRegStr HKCU "${UNINSTKEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTKEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoRepair" 1

  Call AddToPath
SectionEnd

Section "Daemon" SecDaemon
  SectionIn 1
  Delete "$INSTDIR\hestiad-*.old"
  ${If} ${FileExists} "$INSTDIR\hestiad.exe"
    System::Call "kernel32::GetTickCount()i.r0"
    Rename "$INSTDIR\hestiad.exe" "$INSTDIR\hestiad-$0.old"
  ${EndIf}
  File "${BINDIR}\hestiad.exe"
  Delete "$INSTDIR\hestiad-*.old"
  WriteRegStr HKCU "${APPPATHKEY}" "" "$INSTDIR\hestiad.exe"
  ${If} $RestartDaemon == 1
    nsExec::Exec '"$INSTDIR\hestia.exe" daemon start'
    Pop $0
  ${EndIf}
SectionEnd

Section "-Remove unselected daemon"
  ${IfNot} ${SectionIsSelected} ${SecDaemon}
    Delete "$INSTDIR\hestiad.exe"
    Delete "$INSTDIR\hestiad-*.old"
    DeleteRegValue HKCU "${RUNKEY}" "${RUNVALUE}"
    DeleteRegKey HKCU "${APPPATHKEY}"
  ${EndIf}
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCli} "The hestia command. Manages the daemon on this computer and on other computers."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDaemon} "The hestiad daemon. Hosts Minecraft servers on this computer."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Function .onInit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/CLIONLY" $1
  ${IfNot} ${Errors}
    !insertmacro UnselectSection ${SecDaemon}
    Return
  ${EndIf}
  ${If} ${Silent}
    Return
  ${EndIf}
  ${If} ${FileExists} "$INSTDIR\hestia.exe"
  ${AndIfNot} ${FileExists} "$INSTDIR\hestiad.exe"
    !insertmacro UnselectSection ${SecDaemon}
  ${EndIf}
FunctionEnd

Section "Uninstall"
  nsExec::Exec '"$INSTDIR\hestia.exe" daemon stop'
  Pop $0
  DeleteRegValue HKCU "${RUNKEY}" "${RUNVALUE}"
  DeleteRegKey HKCU "${APPPATHKEY}"
  Call un.RemoveFromPath
  Delete "$INSTDIR\hestia.exe"
  Delete "$INSTDIR\hestiad.exe"
  Delete "$INSTDIR\hestiad-*.old"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTKEY}"
SectionEnd

Function StopDaemon
  StrCpy $RestartDaemon 0
  ${IfNot} ${FileExists} "$INSTDIR\hestia.exe"
    Return
  ${EndIf}
  ${If} ${SectionIsSelected} ${SecDaemon}
    nsExec::Exec '"$INSTDIR\hestia.exe" daemon status'
    Pop $0
    ${If} $0 == 0
      StrCpy $RestartDaemon 1
    ${EndIf}
    nsExec::Exec '"$INSTDIR\hestia.exe" daemon stop --keep-servers'
    Pop $0
    ${If} $0 == 0
      Return
    ${EndIf}
  ${EndIf}
  nsExec::Exec '"$INSTDIR\hestia.exe" daemon stop'
  Pop $0
FunctionEnd

Function AddToPath
  ClearErrors
  ReadRegStr $0 HKCU "Environment" "Path"
  ${If} ${Errors}
    DetailPrint "The user PATH could not be read; add $INSTDIR to it manually."
    Return
  ${EndIf}
  ${StrLoc} $1 ";$0;" ";$INSTDIR;" ">"
  ${If} $1 != ""
    Return
  ${EndIf}
  StrLen $1 "$0;$INSTDIR"
  IntOp $2 ${NSIS_MAX_STRLEN} - 1
  ${If} $1 >= $2
    DetailPrint "The user PATH is too long to change safely; add $INSTDIR to it manually."
    Return
  ${EndIf}
  ${If} $0 == ""
    StrCpy $0 "$INSTDIR"
  ${Else}
    StrCpy $0 "$0;$INSTDIR"
  ${EndIf}
  WriteRegExpandStr HKCU "Environment" "Path" "$0"
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
FunctionEnd

Function un.RemoveFromPath
  ClearErrors
  ReadRegStr $0 HKCU "Environment" "Path"
  ${If} ${Errors}
    Return
  ${EndIf}
  ${un.WordReplace} ";$0;" ";$INSTDIR;" ";" "+" $1
  StrCpy $1 $1 "" 1
  StrCpy $1 $1 -1
  ${If} $1 != $0
    WriteRegExpandStr HKCU "Environment" "Path" "$1"
    SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
  ${EndIf}
FunctionEnd
