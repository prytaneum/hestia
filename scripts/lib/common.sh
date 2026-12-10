#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."

if [ -t 1 ]; then _C='\033[1;36m'; _R='\033[0m'; else _C=''; _R=''; fi

log() { printf '%b==>%b %s\n' "$_C" "$_R" "$*"; }

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

host_triple() { rustc -vV | sed -n 's/^host: //p'; }
