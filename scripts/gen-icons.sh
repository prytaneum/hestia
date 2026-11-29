#!/usr/bin/env bash
. "$(dirname "$0")/lib/common.sh"

src="assets/icons/ember.svg"
[ -f "$src" ] || die "missing $src"
command -v magick >/dev/null || die "ImageMagick (magick) is required"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# Tauri's icon command reads rasters, not SVG, and wants a 1024px square.
magick -background none "$src" -resize 1024x1024 "$tmp/app.png"

log "generating crates/desktop/icons"
cargo tauri icon "$tmp/app.png" -o crates/desktop/icons >/dev/null
# Desktop-only project; tauri emits mobile sets unconditionally.
rm -rf crates/desktop/icons/android crates/desktop/icons/ios

log "generating frontend/public/favicon.ico"
magick -background none "$src" \
  -define icon:auto-resize=16,24,32,48,64,256 frontend/public/favicon.ico

# PNG32 + depth 8 is load-bearing: a Q16 ImageMagick writes 16-bit channels by
# default, which tray_icon::Icon::from_rgba cannot take.
log "generating crates/tray/assets/icon.png"
grep -v '<rect' "$src" > "$tmp/mark.svg"
magick -background none "$tmp/mark.svg" -resize 1024x1024 \
  -trim +repage -resize 240x240 \
  -gravity center -background none -extent 256x256 \
  -depth 8 PNG32:crates/tray/assets/icon.png

log "done — commit the regenerated icons"
