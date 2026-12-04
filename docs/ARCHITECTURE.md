# Paste vlv Architecture

## Stack

- Swift Package Manager executable for development without a full Xcode project.
- AppKit lifecycle through `NSApplication` and `NSStatusItem`.
- SwiftUI for the full-width floating clipboard panel anchored to the bottom of
  the screen.
- Carbon `RegisterEventHotKey` for the configurable global shortcut, default
  `Shift-Cmd-Ñ`.
- `NSPasteboard` polling for clipboard capture.
- Core Data with `NSPersistentCloudKitContainer` in local-store mode.

## Runtime Flow

1. `PasteVLvMain` starts `NSApplication` as an accessory menu bar app.
2. `AppDelegate` wires persistence, app state, the clipboard monitor, the hotkey,
   the status menu, the preferences window, and the SwiftUI panel.
3. `ClipboardMonitor` watches `NSPasteboard.general.changeCount` and ignores writes initiated by `PasteController`. That use is recorded separately for Clipboard History order, without changing the saved card's group order or source identity.
4. Captured text, links, files, and images are normalized into
   `CapturedClipboardContent`.
5. `ClipboardRepository` deduplicates by SHA-256 hash and persists the item.
6. `ClipboardPanelView` displays dark Paste-style horizontal history cards,
   preserving line breaks, tabs, and indentation in text previews,
   source-app icons/colors, Finder icons, file names and local paths for each copied file,
   rich URL metadata
   previews, draggable/reorderable pinboard chips and grouped cards, search, color-coded group
   state, Clipboard History reset and first-item preselection on open, mouse drag-rectangle multi-selection,
   `Shift-Arrow` and `Cmd-click` multi-selection, left/right keyboard navigation,
   `Return` paste, `Cmd-A` selection, immediate `Forward Delete` removal, `Cmd-Z` restoration of recent deletions, editable card titles, and double-click paste. A
   global mouse monitor hides its floating panel after a click in another app.
7. `AppState` opens native import/export panels for group backups and delegates
   JSON archive reads/writes to `ClipboardRepository`.
8. `AppState` owns `BackupScheduler` and `SnapshotStore` for automatic
   backups (see Automatic Backups).
9. `AppSettings` persists the selected app language. `AppCopy` supplies English
   (default) or Spanish UI strings; SwiftUI views and the AppKit status menu
   refresh when it changes.
10. `PasteController` places a selected item back on `NSPasteboard` and sends
   `Cmd-V` with `CGEvent`.

## Keyboard Interaction

- `AppState` owns the current card selection so filtering, panel reopen, and
  keyboard movement all share one source of truth.
- Opening the panel resets to Clipboard History, refreshes data, selects the first visible item, and bumps a
  presentation token so the SwiftUI search field takes focus again.
- `ClipboardPanelView` installs a local key monitor scoped to the panel window
  so `Left Arrow`, `Right Arrow`, `Shift-Arrow`, `Return`, `Shift-Return`,
  `Forward Delete`, and `Cmd-Z` still work while the search field has focus.

## Data Model

- `ClipboardItemEntity`
  - `kind`: `text`, `link`, `image`, or `file`
  - `preview`, `searchableText`, optional payload fields
  - source app metadata
  - `contentHash` for deduplication
  - favorite, pinned, optional pinboard assignment, and manual group sort order
- `PinboardEntity`
  - name, color, sort order, creation date
- `AppSettings.hiddenHistoryItemIDs`
  - UUIDs for grouped cards removed from Clipboard History; those cards remain
    available from their pinboard until deleted there
- Images are stored as files in Application Support and referenced by path.
- JSON import/export uses schema version `4` and contains:
  - pinboards with stable UUIDs
  - only grouped clipboard items of kind `text`, including optional custom titles and manual order
  - export metadata and timestamp

## Automatic Backups

- `BackupScheduler` ticks every 10 minutes, on wake, and at launch.
  `AppState.runScheduledBackupIfNeeded()` writes a snapshot when the configured
  interval (`AppSettings.backupInterval`, default 3 h) has passed since
  `lastBackupCheckAt`. The launch snapshot runs before retention cleanup.
- `ClipboardRepository.fetchSnapshotContents()` reads every item and pinboard
  from the store on the main context; encoding, blob linking, and pruning run
  on a serial background queue.
- `SnapshotStore` layout under `Application Support/PasteVLv/Snapshots/`:
  - `snapshots/<epoch>-<reason>-<uuid>.json`: `SnapshotArchive` (items,
    pinboards, hidden-history IDs, `stateHash`). Reason is `automatic`,
    `manual`, or `preRevert`.
  - `blobs/<contentHash>.<ext>`: image attachments, hard-linked (copy fallback)
    and shared between snapshots. Unreferenced blobs are removed on prune.
- `SnapshotState.stateHash` ignores usage dates; automatic and pre-revert
  snapshots are skipped when the hash matches the newest snapshot.
- Retention (`backupRetention`, default 15 days) prunes snapshots by
  `createdAt`.
- `SnapshotDiffer` compares two states by UUID: added, removed, modified
  (title, content, group, favorite, pinned, order, history visibility) and
  pinboard changes.
- The backup history window (`BackupHistoryView` + `BackupHistoryState`) compares a
  snapshot with the previous one or with the current state. Selective restore
  uses `ClipboardRepository.restore(items:)`/`restore(pinboards:)`; missing
  images are copied back from blobs. Full revert writes a `preRevert` snapshot,
  then `ClipboardRepository.replaceAll(items:pinboards:)` and restores
  `hiddenHistoryItemIDs`.
- Snapshots are independent from the JSON export, which stays limited to
  grouped text.

## CloudKit Path

The model is CloudKit-friendly but CloudKit is not turned on yet. To enable it:

1. Install/select full Xcode.
2. Create an Apple Developer team and iCloud container.
3. Convert or wrap this SwiftPM target in an Xcode macOS app project.
4. Add App Sandbox, iCloud Documents/CloudKit, and CloudKit container
   entitlements.
5. Set `description.cloudKitContainerOptions` in `PersistenceController`.
6. Test on two Macs with the same iCloud account before trusting sync.

## Known Constraints

- Interface language is independent of macOS language. Preferences offers
  **🇺🇸 English** by default and **🇲🇽 Español** as the alternate option. The
  choice is stored in `UserDefaults`; user-created pinboard names stay intact.
- Running with `swift run` is useful for development, but the packaged `.app`
  is better for macOS privacy prompts.
- Direct paste needs Accessibility permission.
- General history without group assignment is not part of JSON backup/import
  (automatic snapshots do include it).
- Links, files, and images are intentionally excluded from JSON backup/import to
  keep JSON size under control. Copied files are referenced by path only, even
  in snapshots.
- OCR, shared pinboards, and iOS support are intentionally out of scope.
