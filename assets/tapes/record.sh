#!/usr/bin/env bash
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
export DEMO="$root/target/demo" HESTIA_LOG=warn VHS_NO_SANDBOX=true
unset HESTIA_HOME HESTIA_HOST HESTIA_CONTEXT
hestia="$DEMO/host/hestia"

if [[ ${1:-} == --remote ]]; then
  export DEMO_REMOTE=1
  hostname homeserver
  ip link set lo up
  ip addr add 192.168.1.10/24 dev lo
  socket=$("$hestia" context ls --json | grep -o 'unix://[^"]*')
  mkdir -p "$DEMO/host/data/daemon"
  echo "{\"hosts\":[\"$socket\",\"tcp://0.0.0.0:7420\"]}" >"$DEMO/host/data/daemon/daemon.json"
  trap '"$hestia" daemon stop' EXIT
  "$hestia" daemon start
  "$hestia" server start survival
  cd "$here" && vhs remote.tape
  exit
fi

reset() {
  "$hestia" daemon stop
  rm -rf "$DEMO/host/data/"{daemon,servers,backups} "$DEMO/laptop"
  mkdir -p "$DEMO/laptop"
  cp "$DEMO/build/debug/hestia" "$DEMO/laptop/"
}

create() {
  "$hestia" server create "$1" --software "$2" --game-version "$3" --eula
}

mkdir -p "$DEMO/host" "$root/assets/demo"
CARGO_PROFILE_DEV_OPT_LEVEL=2 CARGO_PROFILE_DEV_DEBUG=0 \
  cargo build -q -p cli -p daemon --manifest-path "$root/Cargo.toml" --target-dir "$DEMO/build"
[[ -x $hestia ]] && "$hestia" daemon stop
cp "$DEMO/build/debug/"{hestia,hestiad} "$DEMO/host/"
trap '"$hestia" daemon stop' EXIT

for tape in "${@:-server content backup remote}"; do
  for name in $tape; do
    echo "==> $name"
    reset
    "$hestia" daemon start
    case $name in
      content) create survival paper 26.3 ;;
      backup) create survival paper 26.3 && "$hestia" server start survival ;;
      remote)
        create survival paper 26.3
        create creative vanilla 26.3
        "$hestia" server start survival
        "$hestia" server stop survival
        "$hestia" daemon stop
        unshare --map-root-user --net --uts "$here/record.sh" --remote
        continue
        ;;
    esac
    (cd "$here" && vhs "$name.tape")
  done
done
