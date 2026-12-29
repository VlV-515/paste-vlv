# Commands

Run them from the repository root.

## Set up

Requires the Xcode Command Line Tools, Node.js 22 or later and Rust stable.

```sh
npm install
```

If `cargo` is not found right after installing Rust, open a new terminal or run
`source "$HOME/.cargo/env"`.

## Run

| Command | What it does |
| --- | --- |
| `npm run app` | Opens the real app with its own data and identifier. Reloads the interface and rebuilds Rust on save. |
| `npm run dev` | Serves only the interface at `http://127.0.0.1:1430`, with fictional data. |

The browser version accepts `?window=preferences`, `?window=backups`, `?lang=es`,
`?theme=light` and `?count=1000`. With `count=0` it is empty. `?update` pretends that there
is a new version, and `?update=fail` that its download fails.

To choose where the data goes:

```sh
PASTE_DATA_DIR="$(mktemp -d)" npm run app
```

Every running copy captures the clipboard, so quit the installed app first.

## Check

| Command | What it does |
| --- | --- |
| `npm run check` | Types and Svelte warnings |
| `npm test` | Selection, card content, shortcuts and matching English and Spanish texts |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Data, import, backups and parity with version 1 |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Rust lints |

## Package

| Command | Result |
| --- | --- |
| `./scripts/package-app.sh` | `dist/Paste vlv.app` |
| `./scripts/package-release.sh` | The app, a ZIP and its checksum in `dist/` |
| `./scripts/package-update.sh` | The signed update and `latest.json`, from the app in `dist/` |
| `./scripts/prepare-sourceforge-release.sh` | `dist/sourceforge/vX.Y.Z/`. Uploads nothing. |
| `./scripts/publish-sourceforge.sh` | Uploads that folder to SourceForge |

The version comes from `package.json`. The app is signed with `CODESIGN_IDENTITY`, or
with the certificate of `./scripts/local-certificate.sh`, or ad hoc if there is none.
Only the first two keep the Accessibility permission between builds. See
[release.md](release.md#signing).

## Icon

Edit `src-tauri/icons/icon.svg` or `tray.svg`, then run:

```sh
./scripts/generate-icons.sh
```
