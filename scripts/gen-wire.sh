#!/usr/bin/env bash
. "$(dirname "$0")/lib/common.sh"

log "generating the wire table from the WIT…"
HESTIA_GEN_WIRE=1 cargo test the_fixture_table >/dev/null

log "generating the TypeScript client from the table…"
(cd packages/ui && HESTIA_GEN_WIRE=1 bun run test generate >/dev/null)

log "wrote crates/kernel/tests/wire/shapes.json and packages/ui/tests/wire/generated"
