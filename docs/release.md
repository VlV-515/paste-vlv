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
Paste-vlv-2.2.0-macos-arm64-unsigned.zip
Paste-vlv-2.2.0-macos-arm64-unsigned.zip.sha256
```

The name has the processor of the Mac that builds it.

## Publish

```sh
git tag -a v2.2.0 -m "v2.2.0"
git push origin main v2.2.0
gh release create v2.2.0 \
  dist/Paste-vlv-2.2.0-macos-arm64-unsigned.zip \
  dist/Paste-vlv-2.2.0-macos-arm64-unsigned.zip.sha256 \
  --title "Paste vlv v2.2.0" \
  --notes-file .github/release-notes/v2.2.0.md
```

## Signing

macOS ties the Accessibility permission to the signature. Without a certificate every
build is another app and loses it, so create one once, only for this Mac:

```sh
./scripts/local-certificate.sh
```

`package-app.sh` uses it from then on, and every version keeps the permission. The
change from a build without it asks one last time. To check a build, compare this line
with the one of the installed app. It must have the same `certificate leaf`:

```sh
codesign -d -r- "dist/Paste vlv.app"
```

**Do not delete `Paste vlv local` from Keychain Access.** A new certificate is another
signature, and everyone would have to give the permission again. Its key cannot be
exported, so releases always come from this Mac. It lasts ten years.

macOS still warns the first time the app is opened. Avoiding that needs the paid Apple
Developer Program:

```sh
CODESIGN_IDENTITY="Developer ID Application: Name (TEAMID)" ./scripts/package-app.sh
```

Then notarize with `xcrun notarytool` and staple with `xcrun stapler`.
