---
name: paste-vlv-development
description: Build and maintain Paste vlv, a macOS clipboard manager made with Tauri 2, Rust and Svelte 5. Use to implement, review, debug, package or document its capture, paste, panel, groups, backups, preferences or data.
---

# Paste vlv development

1. Read `AGENTS.md`, `.codex/project-brief.md` and `.codex/rules/*.md`.
2. Find the owner of the behavior in `docs/ARCHITECTURE.md`.
3. Change that part. A new command goes through `commands.rs`, `lib.rs`,
   `lib/api.ts` and `lib/demo.ts`.
4. Try the interface with `npm run dev`; `docs/commands.md` lists its options.
5. Run the checks in `AGENTS.md`.
6. Update the docs that the change makes wrong, and commit locally.
