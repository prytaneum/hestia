!include "nsDialogs.nsh"

!macro NSIS_HOOK_PREFINISHPAGE
  !searchreplace HESTIA_BINDIR "${MAINBINARYSRCPATH}" "${MAINBINARYNAME}.exe" ""
  !define HESTIA_SERVER_SETUP "hestia-server_${VERSION}_x64-setup.exe"

  Var HestiaServerCheckbox

  Page custom HestiaServerPage HestiaServerPageLeave

  Function HestiaServerPage
    ${If} $PassiveMode = 1
      Abort
    ${EndIf}
    !insertmacro MUI_HEADER_TEXT "Hestia Server" "Optional component"
    nsDialogs::Create 1018
    Pop $0
    ${NSD_CreateLabel} 0 0 100% 36u "Hestia Server installs the hestia command and the hestiad daemon that hosts Minecraft servers. It turns on server management in the app and is installed and removed separately."
    Pop $0
    ${NSD_CreateCheckbox} 0 44u 100% 12u "Install Hestia Server (CLI && daemon)"
    Pop $HestiaServerCheckbox
    nsDialogs::Show
  FunctionEnd

  Function HestiaServerPageLeave
    ${NSD_GetState} $HestiaServerCheckbox $0
    ${If} $0 <> ${BST_CHECKED}
      Return
    ${EndIf}
    InitPluginsDir
    File "/oname=$PLUGINSDIR\${HESTIA_SERVER_SETUP}" "${HESTIA_BINDIR}${HESTIA_SERVER_SETUP}"
    ExecWait '"$PLUGINSDIR\${HESTIA_SERVER_SETUP}" /S' $0
    ${If} $0 <> 0
      MessageBox MB_ICONEXCLAMATION|MB_OK "Hestia Server could not be installed. Run its installer separately."
    ${EndIf}
  FunctionEnd
!macroend
