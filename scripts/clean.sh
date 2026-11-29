#!/usr/bin/env bash
. "$(dirname "$0")/lib/common.sh"
cargo clean "$@"
rm -rf frontend/dist frontend/node_modules crates/desktop/gen
