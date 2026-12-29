# Paste vlv

<p align="center">
  <img src="docs/images/app-icon.png" width="144" height="144" alt="Paste vlv app icon: a stack of colored cards, the newest one in front">
</p>

<p align="center">
  <strong>Everything you copy, one shortcut away.</strong><br>
  A fast and private clipboard manager for macOS.
</p>

<p align="center">
  <a href="#get-paste-vlv"><strong>Get it</strong></a>
  ·
  <a href="https://github.com/VlV-515/paste-vlv/releases">Releases</a>
  ·
  <a href="https://sourceforge.net/projects/paste-vlv/">SourceForge</a>
  ·
  <a href="#keyboard">Keyboard</a>
  ·
  <a href="#backups">Backups</a>
  ·
  <a href="#faster-than-before">Performance</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-2.2.0-E6B450" alt="Version 2.2.0">
  <img src="https://img.shields.io/badge/macOS-13%2B-000000?logo=apple&logoColor=white" alt="macOS 13 or later">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-DEA584?logo=rust&logoColor=white" alt="Built with Rust and Tauri 2">
  <img src="https://img.shields.io/badge/Telemetry-None-2D7FF9" alt="No telemetry">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-8A2BE2" alt="MIT License"></a>
</p>

![The Paste vlv panel with cards for code, a link, an image, a color, a message and a file](docs/images/panel.png)

Press `⇧⌘Ñ` and a strip with everything you copied slides over any app. Type to search, press `⏎`, and it is pasted where you were writing.

No account and no subscription. Your history never leaves your Mac.

## Why Paste vlv?

- **You see what you copied.** Code keeps its colors, a color shows its swatch, links show their site, and images and files show themselves.
- **Your hands stay on the keyboard.** Search, choose, paste, group and undo without the mouse.
- **It does not get in the way.** The panel floats over the app you are using without taking its place, even in full screen.
- **Groups for what you reuse.** Give them a color, drag cards into them and put them in your order.
- **Backups that explain themselves.** See what changed between two moments, and restore one card or everything.
- **Private by default.** It skips what password managers mark as private, and the apps you exclude.

![The Coast trip group in the light theme and in Spanish](docs/images/panel-light.png)

## Faster than before

Version 2 is a complete rewrite, from Swift to Rust. The app takes more space on disk, and does everything else with less:

| | 1.9.0 (Swift) | 2.0.0 (Rust) | |
| --- | --- | --- | --- |
| Opening the panel | 75 ms | **20 ms** | 3.7× faster |
| From `⏎` to pasted in another app | 272 ms | **230 ms** | 1.2× faster |
| The same, with a large image | 740 to 1,080 ms | **260 ms** | About 3× faster |
| Searching 1,000 items | 4.6 ms | **2.2 ms** | 2.1× faster |
| Saving a copied text | 0.32 ms | **0.08 ms** | 4× faster |
| Making a backup | 27 ms | **7.8 ms** | 3.5× faster |
| Comparing two backups | 15.7 ms | **2.1 ms** | 7.5× faster |
| CPU while idle, share of one core | 1.3% | **0.3%** | 4× less |
| Memory | 128 MB | **119 MB** | 7% less |
| Memory with large images on screen | 520 MB | **129 MB** | 4× less |
| Size on disk | **4.8 MB** | 8.9 MB | 1.9× more |

<sub>Measured in December 2026 on an Apple M2 with macOS 27.0.1. Both versions had the same 1,000 fictional items, 61 of them images. Memory adds every helper process. Opening is the time until macOS shows the window. [How it was measured](docs/performance.md).</sub>

## Get Paste vlv

### Download

1. Download the ZIP from [Releases](https://github.com/VlV-515/paste-vlv/releases). It is for Macs with Apple silicon; on an Intel Mac, build it from source.
2. If you have version 1, quit it.
3. Move `Paste vlv.app` to `/Applications` and open it.

The app is signed locally, not notarized by Apple, so macOS may block it the first time. Allow it in **System Settings > Privacy & Security**.

### Build from source

You need the Xcode Command Line Tools, Node.js 22 or later, and [Rust](https://rustup.rs).

```sh
git clone https://github.com/VlV-515/paste-vlv.git
cd paste-vlv
./scripts/package-app.sh
open "dist/Paste vlv.app"
```

### Let it paste for you

macOS asks for permission before an app can paste into another. Turn on **Paste vlv** in **System Settings > Privacy & Security > Accessibility**. Without it, choosing a card copies it and you paste it yourself with `⌘V`.

The permission stays when you update. Only when you come from 2.2.0 or earlier, or from a build without the same certificate, remove Paste vlv from that list and add it again.

### Coming from version 1

Your items, groups, preferences and backups are brought over the first time you open version 2. The old database is only read, so you can go back to 1.9.0. What you copy in version 2 does not appear there.

## Keyboard

| Action | Keys |
| --- | --- |
| Open or close the panel | `⇧⌘Ñ`, or the one you choose |
| Search | Just type |
| Choose a card | `←` `→` |
| Paste | `⏎` or double-click |
| Paste as plain text | `⇧⏎` |
| Paste one of the first nine | `⌘1` to `⌘9` |
| Change group | `⌘←` `⌘→` |
| Open one of the first nine groups | `⌥1` to `⌥9` |
| Back to the history | `⌥0` |
| Select several | `⇧←` `⇧→`, `⌘`-click, `⇧`-click, or drag around them |
| Select all | `⌘A` |
| Delete, and undo | `⌘⌫`, `⌘Z` |
| Clear the search, then close | `Esc` |

`⇧⌘Ñ` is the key to the right of `L`. On a US keyboard that is `⇧⌘;`.

Right-click a card to rename it, add it to a group, or mark it as a favorite or pinned.

## Groups

Drag a card to a group, and drag cards and groups to reorder them. A card in a group never expires, and deleting it from the history leaves it in its group.

## Backups

Paste vlv saves its whole state every 3 hours and keeps it for 15 days. You can change both. Nothing is written if nothing changed.

![Backup history with a timeline on the left and the changes of one backup](docs/images/backups.png)

Compare a backup with the one before it or with the current state, choose what you want back, or revert everything. Reverting backs up the current state first, so it can be undone too.

You can delete one backup or all of them from the same window. To delete the history, the groups and the backups at once, use **Preferences > History > Erase everything**. That cannot be undone.

## Move to another Mac

**Preferences > Backups > Move to another Mac** exports one ZIP to Downloads with your preferences, history, groups, images and backups. On the other Mac, open the app and import it from the same place.

- Importing replaces what is there. The history and groups are backed up first; the preferences are not.
- The ZIP is not encrypted and holds everything you copied, so keep it somewhere safe.
- Copied files travel only as paths, and macOS asks again for the Accessibility permission.

## Preferences

![General preferences](docs/images/preferences.png)

- 🇺🇸 English and 🇲🇽 Español
- Dark, light, or the same as the system
- History for a day, a week, a month, a year or forever
- Apps that are never captured
- Whether to look for updates
- Space used by images that no item needs

## Privacy

- What you copy never leaves your Mac: no sync, analytics or link previews. Links open only when you ask.
- The only connection the app makes is to its releases on GitHub, to look for [updates](#updates) and download the one you accept. It sends nothing about you or your clipboard, though GitHub sees your IP address, like any site. You can turn off the automatic search.
- Everything is in `~/Library/Application Support/PasteVLv`, without encryption. Anyone who can use your account can read it.
- What an app marks as private is skipped. Not every app marks its passwords, so exclude the ones you do not trust or pause the capture.

## Updates

On opening, and every 6 hours, the app asks GitHub for the last release. When there is a new one, the menu bar menu says so and a button appears in the panel. Nothing is downloaded or installed until you choose **Update and restart** in **Preferences > Updates**, and only versions signed by the author are accepted.

You can turn the search off there, and still use **Check now**. Version 2.2.0 and earlier do not have this: install the next one by hand.

## Not included

Sync between Macs, shared groups, text recognition in images, and versions for iPhone, Windows or Linux.

## Development

Rust handles the clipboard, the data and macOS. Svelte draws the interface in the system WebView.

- [Architecture](docs/ARCHITECTURE.md)
- [Commands](docs/commands.md)
- [Releases](docs/release.md)

Ideas and bug reports are welcome in [Issues](https://github.com/VlV-515/paste-vlv/issues).

## License

Copyright © 2026 VlV. Released under the [MIT License](LICENSE).
