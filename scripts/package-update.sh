#!/usr/bin/env bash
# Signs dist/Paste vlv.app as an update and writes dist/latest.json, which installed apps read.
set -euo pipefail

APP_BUNDLE_NAME="Paste vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
CONFIG="$ROOT_DIR/src-tauri/tauri.conf.json"
KEY="${TAURI_SIGNING_PRIVATE_KEY_PATH:-$HOME/.tauri/paste-vlv.key}"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
PACKAGE="Paste-vlv-$VERSION-macos-$(uname -m).app.tar.gz"
NOTES="$ROOT_DIR/.github/release-notes/v$VERSION.md"
APP_DIR="$DIST_DIR/$APP_BUNDLE_NAME.app"

PUBKEY="$(node -p "require('$CONFIG').plugins.updater.pubkey")"
if [[ -z "$PUBKEY" || ! -f "$KEY" || ! -f "$KEY.pub" ]]; then
  echo "There is no key to sign updates. See docs/release.md" >&2
  exit 1
fi
# Signed with another key, every installed app would refuse this version.
if [[ "$(tr -d '[:space:]' < "$KEY.pub")" != "$PUBKEY" ]]; then
  echo "$KEY.pub is not the key in tauri.conf.json" >&2
  exit 1
fi
if [[ ! -f "$NOTES" ]]; then
  echo "Write the notes first: $NOTES" >&2
  exit 1
fi
if [[ "$(plutil -extract CFBundleShortVersionString raw "$APP_DIR/Contents/Info.plist")" != "$VERSION" ]]; then
  echo "dist has another version. Run scripts/package-release.sh" >&2
  exit 1
fi
codesign --verify --deep --strict "$APP_DIR"
# An ad-hoc signature is new in every build, so everyone would lose the Accessibility permission.
if [[ "$(codesign -d -r- "$APP_DIR" 2>/dev/null)" != *certificate* ]]; then
  echo "The app is not signed with a certificate. Run scripts/local-certificate.sh and package it again" >&2
  exit 1
fi

cd "$DIST_DIR"
rm -f "$PACKAGE" "$PACKAGE.sig" latest.json
# Without this, tar adds files that break the signature of the app.
COPYFILE_DISABLE=1 tar --no-xattrs -czf "$PACKAGE" "$APP_BUNDLE_NAME.app"

# Asks for the password of the key, unless it is in TAURI_SIGNING_PRIVATE_KEY_PASSWORD.
(cd "$ROOT_DIR" && npx tauri signer sign --private-key-path "$KEY" --app-version "$VERSION" "$DIST_DIR/$PACKAGE")

node - "$CONFIG" "$NOTES" "$VERSION" "$PACKAGE" <<'JS'
const fs = require('node:fs');
const [config, notes, version, file] = process.argv.slice(2);
const [endpoint] = JSON.parse(fs.readFileSync(config, 'utf8')).plugins.updater.endpoints;
const url = endpoint.replace('/latest/download/latest.json', `/download/v${version}/${file}`);
if (url === endpoint) throw new Error('Unexpected endpoint in tauri.conf.json');
// Only what is new: the steps to update and to download are for a manual installation.
const text = fs.readFileSync(notes, 'utf8').split(/^## (?:Updating|Download)/m)[0].replace(/^# .*\n+/, '').trim();
const target = `darwin-${process.arch === 'arm64' ? 'aarch64' : 'x86_64'}`;
const signature = fs.readFileSync(`${file}.sig`, 'utf8').trim();
const release = { version, notes: text, pub_date: new Date().toISOString(), platforms: { [target]: { signature, url } } };
fs.writeFileSync('latest.json', `${JSON.stringify(release, null, 2)}\n`);
JS

echo "Created $DIST_DIR/$PACKAGE"
echo "Created $DIST_DIR/latest.json"
