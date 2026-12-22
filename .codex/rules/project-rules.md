# Project rules

- Keep it personal, standalone and only for macOS.
- Never log, send or show copied content outside the app.
- Rust owns data and rules. The interface only draws and calls `lib/api.ts`.
- `unsafe` only in `src-tauri/src/macos/`.
- Pages ask for images by id, never by path.
- Every text goes in `lib/i18n.svelte.ts`, in both languages. Group names are
  content: do not translate them.
- Confirm what cannot be undone. Offer undo for the rest.
- Changes to the data need a test, and must open the data of earlier versions.
- Keep reading the backup and group files that earlier versions wrote.
