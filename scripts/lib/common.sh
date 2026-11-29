#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."

if [ -t 1 ]; then _C='\033[1;36m'; _R='\033[0m'; else _C=''; _R=''; fi

log() { printf '%b==>%b %s\n' "$_C" "$_R" "$*"; }

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

# The tool is *run*, not merely located: Windows ships an App Execution Alias
# for `python` that sits on PATH, satisfies `command -v`, and then prints an
# advert for the Microsoft Store instead of running anything. Several version
# flags are tried because there is no one spelling every tool answers.
require() {
  local tool="$1" hint="${2:-}" flag
  if command -v "$tool" > /dev/null 2>&1; then
    for flag in --version -v -V; do
      "$tool" "$flag" > /dev/null 2>&1 && return 0
    done
  fi
  die "$tool is required${hint:+ — $hint}"
}
