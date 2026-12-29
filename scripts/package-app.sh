#!/usr/bin/env bash
# Builds a release version and leaves it signed in dist/Paste vlv.app.
set -euo pipefail

APP_BUNDLE_NAME="Paste vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILT_APP="$ROOT_DIR/src-tauri/target/release/bundle/macos/$APP_BUNDLE_NAME.app"
APP_DIR="$ROOT_DIR/dist/$APP_BUNDLE_NAME.app"
CODESIGN_IDENTITY="${CODESIGN_IDENTITY:-}"
# From scripts/local-certificate.sh, if it was used on this Mac.
LOCAL_IDENTITY="$(security find-identity -p codesigning | awk '/"Paste vlv local"/ { print $2; exit }')"

# rustup installs here; a shell opened before the install does not have it in PATH.
if ! command -v cargo >/dev/null && [[ -f "$HOME/.cargo/env" ]]; then
  source "$HOME/.cargo/env"
fi
if ! command -v cargo >/dev/null; then
  echo "Rust is missing. Install it from https://rustup.rs" >&2
  exit 1
fi

cd "$ROOT_DIR"
[[ -d node_modules ]] || npm ci

# Rust writes source paths into the binary; without this they include the user name.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/home --remap-path-prefix=$ROOT_DIR=/paste-vlv"

# Signing happens below, once, on the final copy.
env -u APPLE_SIGNING_IDENTITY npm run tauri build -- --bundles app

mkdir -p "$ROOT_DIR/dist"
rm -rf "$APP_DIR"
ditto "$BUILT_APP" "$APP_DIR"

if [[ -z "$CODESIGN_IDENTITY" && -n "$LOCAL_IDENTITY" ]]; then
  codesign --force --deep --timestamp=none --sign "$LOCAL_IDENTITY" "$APP_DIR"
  echo "Signed $APP_DIR with the local certificate"
elif [[ -z "$CODESIGN_IDENTITY" || "$CODESIGN_IDENTITY" == "-" ]]; then
  codesign --force --deep --sign - "$APP_DIR"
  echo "Ad-hoc signed $APP_DIR"
else
  codesign --force --deep --options runtime --timestamp --sign "$CODESIGN_IDENTITY" "$APP_DIR"
  echo "Developer ID signed $APP_DIR"
fi
codesign --verify --deep --strict "$APP_DIR"
echo "Created $APP_DIR"
