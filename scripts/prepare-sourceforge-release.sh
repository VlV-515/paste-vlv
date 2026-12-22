#!/usr/bin/env bash
# Leaves the files for SourceForge in dist/sourceforge/. Uploads nothing.
set -euo pipefail

APP_NAME="Paste-vlv"
APP_BUNDLE_NAME="Paste vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
TAG="v$VERSION"
DIST_DIR="$ROOT_DIR/dist"
SOURCEFORGE_DIR="$DIST_DIR/sourceforge/$TAG"
ARCHIVE_NAME="$APP_NAME-$VERSION-macos-$(uname -m)-unsigned.zip"
CHECKSUM_NAME="$ARCHIVE_NAME.sha256"

if [[ ! -f "$DIST_DIR/$ARCHIVE_NAME" || ! -f "$DIST_DIR/$CHECKSUM_NAME" ]]; then
  "$ROOT_DIR/scripts/package-release.sh"
fi

rm -rf "$SOURCEFORGE_DIR"
mkdir -p "$SOURCEFORGE_DIR"

cp "$DIST_DIR/$ARCHIVE_NAME" "$SOURCEFORGE_DIR/$ARCHIVE_NAME"
cp "$DIST_DIR/$CHECKSUM_NAME" "$SOURCEFORGE_DIR/$CHECKSUM_NAME"

cat > "$SOURCEFORGE_DIR/readme.md" <<README
# Paste vlv $TAG

A fast and private clipboard manager for macOS.

## Requirements

- macOS 13 or later. This file is for $(uname -m) Macs.
- Accessibility permission, to paste into other apps.

## Install

1. Download \`$ARCHIVE_NAME\` and \`$CHECKSUM_NAME\`.
2. Check the download:

   \`\`\`sh
   shasum -a 256 -c $CHECKSUM_NAME
   \`\`\`

3. Quit version 1 if you have it.
4. Unzip, move \`$APP_BUNDLE_NAME.app\` to \`/Applications\` and open it.

The app is signed locally and not notarized by Apple, so macOS may block it the
first time. Allow it in System Settings > Privacy & Security.

## Release notes

https://github.com/VlV-515/paste-vlv/releases/tag/$TAG
README

echo "Prepared $SOURCEFORGE_DIR"
