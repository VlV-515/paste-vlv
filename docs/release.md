# Releases

GitHub Releases is the main source. SourceForge is a copy; see
[sourceforge.md](sourceforge.md).

## Prepare

1. Set the version in `package.json` and `src-tauri/Cargo.toml`.
2. Write `.github/release-notes/vX.Y.Z.md`.
3. Run the checks in [commands.md](commands.md), then:

   ```sh
   ./scripts/package-release.sh
   ```

It leaves in `dist/`:

```text
Paste vlv.app
Paste-vlv-2.1.0-macos-arm64-unsigned.zip
Paste-vlv-2.1.0-macos-arm64-unsigned.zip.sha256
```

The name has the processor of the Mac that builds it.

## Publish

```sh
git tag -a v2.1.0 -m "v2.1.0"
git push origin main v2.1.0
gh release create v2.1.0 \
  dist/Paste-vlv-2.1.0-macos-arm64-unsigned.zip \
  dist/Paste-vlv-2.1.0-macos-arm64-unsigned.zip.sha256 \
  --title "Paste vlv v2.1.0" \
  --notes-file .github/release-notes/v2.1.0.md
```

## Signing

The app is signed locally, so macOS warns the first time, and may ask again for
the Accessibility permission after each update. Avoiding both needs the paid Apple
Developer Program:

```sh
CODESIGN_IDENTITY="Developer ID Application: Name (TEAMID)" ./scripts/package-app.sh
```

Then notarize with `xcrun notarytool` and staple with `xcrun stapler`.
