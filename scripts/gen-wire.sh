#!/usr/bin/env bash
. "$(dirname "$0")/lib/common.sh"

log "generating the wire tables and the daemon dispatch from the WIT…"
HESTIA_GEN_WIRE=1 cargo test --test wire >/dev/null

log "generating the TypeScript API from the tables…"
(cd packages/ui && HESTIA_GEN_WIRE=1 bun run test generate >/dev/null)

log "wrote crates/kernel/src/wire/ui.json, crates/kernel/src/api/dispatch.rs, packages/ui/src/api, and the fixture's table and client"
