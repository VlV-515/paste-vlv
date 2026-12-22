#!/usr/bin/env bash
# Packages the version in package.json as a ZIP with its checksum, both in dist/.
set -euo pipefail

APP_NAME="Paste-vlv"
APP_BUNDLE_NAME="Paste vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
ARCHIVE_NAME="$APP_NAME-$VERSION-macos-$(uname -m)-unsigned.zip"
CHECKSUM_NAME="$ARCHIVE_NAME.sha256"
ARCHIVE_PATH="$DIST_DIR/$ARCHIVE_NAME"
CHECKSUM_PATH="$ARCHIVE_PATH.sha256"

"$ROOT_DIR/scripts/package-app.sh"

rm -f "$ARCHIVE_PATH" "$CHECKSUM_PATH"

(
  cd "$DIST_DIR"
  ditto -c -k --keepParent "$APP_BUNDLE_NAME.app" "$ARCHIVE_NAME"
)

(
  cd "$DIST_DIR"
  shasum -a 256 "$ARCHIVE_NAME" > "$CHECKSUM_NAME"
)

echo "Created $ARCHIVE_PATH"
echo "Created $CHECKSUM_PATH"
