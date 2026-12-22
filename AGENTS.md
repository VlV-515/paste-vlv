# Paste vlv Agent Guide

- Always use the local `caveman` skill in `ultra` mode for this project.

A private clipboard manager for macOS, built with Tauri 2, Rust and Svelte 5. It
must feel like a Mac utility: instant, driven by the keyboard, and quiet.

## Start here

- `.codex/project-brief.md`: what the product is and is not.
- `.codex/rules/*.md`: read them before editing code.
- `docs/ARCHITECTURE.md`: where each thing lives, and why.
- `docs/commands.md`: run, check and package.

## Rules

- Keep it personal and standalone: no company, ERP or workplace references.
- Clipboard data is sensitive. Never log it, send it, or use the real data in
  tests or screenshots. Use `PASTE_DATA_DIR` or `npm run dev`.
- Do not open the app unless the user asks. A second copy also captures the
  clipboard.
- Do not enable iCloud without a developer account and a design for it.
- Direct paste needs the Accessibility permission. That is not a bug.
- Do not version `build/`, `dist/` or `src-tauri/target/`.

## Before a commit

```sh
npm run check && npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

Also run `./scripts/package-app.sh` if startup, permissions or packaging change.
Commit locally in focused steps. Do not push unless asked.
