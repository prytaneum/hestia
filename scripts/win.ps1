#   scripts\win.ps1                                         # the verbs it found
#   scripts\win.ps1 run      [--shell|--desktop|--daemon] [--release] [hestia args...]
#   scripts\win.ps1 build    [cli|daemon|desktop|all] [cargo flags...]
#   scripts\win.ps1 package  [all|bundle|portable]
param(
  [Parameter(Position = 0)][string]$Command,
  [Parameter(ValueFromRemainingArguments = $true)][string[]]$Rest
)

$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

function Find-Bash {
  $candidates = @(
    "$env:ProgramFiles\Git\bin\bash.exe",
    "${env:ProgramFiles(x86)}\Git\bin\bash.exe",
    "$env:LOCALAPPDATA\Programs\Git\bin\bash.exe"
  )
  foreach ($c in $candidates) { if ($c -and (Test-Path $c)) { return $c } }
  # PATH fallback, but never System32\bash.exe (the WSL launcher).
  $cmd = Get-Command bash.exe -ErrorAction SilentlyContinue |
    Where-Object { $_.Source -notmatch 'System32' } |
    Select-Object -First 1
  if ($cmd) { return $cmd.Source }
  throw "Git Bash not found. Install Git for Windows: https://git-scm.com/download/win"
}

function Stop-Hestia {
  if (-not (Get-Process hestiad -ErrorAction SilentlyContinue)) { return }
  Get-Process hestiad -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
  for ($i = 0; $i -lt 20 -and (Get-Process hestiad -ErrorAction SilentlyContinue); $i++) {
    Start-Sleep -Milliseconds 250
  }
}

$scripts = @{}
Get-ChildItem "scripts/*.sh" | ForEach-Object {
  $scripts[$_.BaseName] = "scripts/$($_.Name)"
}

if (-not $Command -or -not $scripts.ContainsKey($Command)) {
  Write-Host "usage: win.ps1 <$(($scripts.Keys | Sort-Object) -join '|')> [args...]"
  if ($Command) { exit 1 } else { exit 0 }
}

# A build (and the dev loop, which builds on entry) must not race a running
# daemon: stop every instance first so the overwrite succeeds and the next
# spawn is the new binary.
if ($Command -eq "build" -or $Command -eq "run") { Stop-Hestia }

# The Windows half of run.sh's isolation. A debug build scopes its own endpoint;
# a release build is not contained, so it gets a dev-only one (a named pipe
# rather than run.sh's unix socket path). Also drop mise's PATH snapshot so its
# prompt hook in the dev subshell re-baselines from the stripped PATH instead of
# resurrecting the installed hestia.
if ($Command -eq "run") {
  if (($Rest -contains '--release') -and -not $env:HESTIA_SOCK) {
    $env:HESTIA_SOCK = '\\.\pipe\hestia-hestiad-dev'
  }
  Get-ChildItem Env:__MISE_* -ErrorAction SilentlyContinue |
    ForEach-Object { Remove-Item "Env:$($_.Name)" }

  if (-not $Rest) {
    Write-Host "Building daemon + tray + CLI (debug)"
    cargo build -p daemon -p tray -p cli
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $bindir = Join-Path (Get-Location) "target\debug"
    $env:PATH = (($env:PATH -split ';') | Where-Object {
        $_ -and -not (Test-Path (Join-Path $_ 'hestia.exe')) -and
        -not (Test-Path (Join-Path $_ 'hestiad.exe'))
      }) -join ';'
    $env:PATH = "$bindir;$env:PATH"
    $env:HESTIA_DEV = "1"

    $ps = Get-Command pwsh -ErrorAction SilentlyContinue
    if ($ps) { $ps = $ps.Source } else { $ps = (Get-Command powershell).Source }

    Write-Host "hestia + hestiad on PATH ($bindir). 'exit' to leave."
    try {
      & $ps -NoLogo
    } finally {
      & "$bindir\hestia.exe" daemon stop *> $null
    }
    exit 0
  }
}

$bash = Find-Bash
& $bash $scripts[$Command] @Rest
exit $LASTEXITCODE
