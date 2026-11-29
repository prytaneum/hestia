#!/usr/bin/env bash
. "$(dirname "$0")/lib/common.sh"

gen_dir="$PWD/frontend/src/api/types/generated"

log "generating TypeScript bindings from proto…"
rm -rf "$gen_dir"
cargo test -p proto --features ts >/dev/null

python scripts/lib/gen-barrels.py
python scripts/lib/gen-channels.py

log "wrote $gen_dir, per-module barrels and the channel table"
