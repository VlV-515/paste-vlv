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
Paste-vlv-2.3.0-macos-arm64-unsigned.zip
Paste-vlv-2.3.0-macos-arm64-unsigned.zip.sha256
```

The name has the processor of the Mac that builds it.

Then sign the update for the apps already installed. It asks for the password of the
[key](#key-for-updates), and refuses an app without a certificate:

```sh
./scripts/package-update.sh
```

```text
Paste-vlv-2.3.0-macos-arm64.app.tar.gz
latest.json
```

The app shows the notes up to `## Updating` or `## Download`.

## Publish

```sh
git tag -a v2.3.0 -m "v2.3.0"
git push origin main v2.3.0
gh release create v2.3.0 \
  dist/Paste-vlv-2.3.0-macos-arm64-unsigned.zip \
  dist/Paste-vlv-2.3.0-macos-arm64-unsigned.zip.sha256 \
  dist/Paste-vlv-2.3.0-macos-arm64.app.tar.gz dist/latest.json \
  --title "Paste vlv v2.3.0" \
  --notes-file .github/release-notes/v2.3.0.md
```

Installed apps read `latest.json` from the release marked as latest, so a release without
it leaves them without updates. Drafts and prereleases are not offered.

## Key for updates

Create it once, outside the repository, with a password:

```sh
mkdir -p ~/.tauri
npx tauri signer generate -w ~/.tauri/paste-vlv.key
```

Copy the content of `~/.tauri/paste-vlv.key.pub` to `plugins.updater.pubkey` in
`src-tauri/tauri.conf.json`. That half is public. While it is empty, the app does not
look for updates.

**Keep a copy of `paste-vlv.key` and its password outside this Mac, and never publish them.**
Without them no installed app can be updated again, and anyone who has them can sign updates.
The first version with a key is installed by hand; the next ones arrive on their own.

To use another file, set `TAURI_SIGNING_PRIVATE_KEY_PATH`.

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
