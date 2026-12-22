#!/usr/bin/env bash
# Renders src-tauri/icons/{icon,tray}.svg to every file the app and the README use. macOS only.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ICONS="$ROOT_DIR/src-tauri/icons"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

render() { sips -s format png "$1" --out "$2" >/dev/null; }
resize() { sips -z "$1" "$1" "$WORK/icon.png" --out "$2" >/dev/null; }

render "$ICONS/icon.svg" "$WORK/icon.png"
render "$ICONS/tray.svg" "$ICONS/tray.png"
resize 32 "$ICONS/32x32.png"
resize 128 "$ICONS/128x128.png"
resize 256 "$ICONS/128x128@2x.png"
resize 512 "$ROOT_DIR/docs/images/app-icon.png"

mkdir "$WORK/icon.iconset"
for points in 16 32 128 256 512; do
  resize "$points" "$WORK/icon.iconset/icon_${points}x${points}.png"
  resize "$((points * 2))" "$WORK/icon.iconset/icon_${points}x${points}@2x.png"
done
iconutil -c icns "$WORK/icon.iconset" -o "$ICONS/icon.icns"
echo "Icons ready in $ICONS"
