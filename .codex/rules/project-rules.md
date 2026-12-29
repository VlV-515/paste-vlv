# Project rules

- Keep it personal, standalone and only for macOS.
- Never log, send or show copied content outside the app.
- Rust owns data and rules. The interface only draws and calls `lib/api.ts`.
- The only network use is `update.rs`, which looks for new versions in the app's GitHub
  releases. It can be turned off, sends nothing about the user or what they copy, and never
  downloads or installs without a click. Add no other.
- An update is installed only with a valid signature for the version it announces. Never
  weaken that, and never put the private key in the repository or in a log.
- `unsafe` only in `src-tauri/src/macos/`.
- Pages ask for images by id, never by path.
- Every text goes in `lib/i18n.svelte.ts`, in both languages. Group names are
  content: do not translate them.
- Confirm what cannot be undone. Offer undo for the rest.
- Changes to the data need a test, and must open the data of earlier versions.
- Keep reading the backups and the ZIPs that earlier versions wrote.
