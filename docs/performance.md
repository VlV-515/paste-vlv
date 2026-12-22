# Performance: 1.9.0 and 2.0.0

Measured on December 21, 2026, on an Apple M2 with macOS 27.0.1. Both versions
started from the same fictional data: 1,000 items (750 texts, 187 links, 61
images of 2560 × 1600 and 2 groups of files) in 4 groups. They ran one at a time,
with their data in temporary folders.

## The whole app

| | 1.9.0 | 2.0.0 |
| --- | --- | --- |
| Opening the panel, median of 15, by round | 75, 58, 75 ms | 19, 22, 25, 20 ms |
| Memory | 126 and 128 MB | 119 MB |
| Memory after copying 8 large images | 518 and 520 MB | 129 MB |
| CPU while idle | 1.3% | 0.1 to 0.4% |
| CPU while idle, after the large images | 4.8 and 6.9% | 0.4% |
| CPU to notice and save a text | 77 to 119 ms | 55 to 62 ms |
| CPU to notice and save a large image | 208 to 241 ms | 136 to 146 ms |
| From copying a text to having it saved | 390 to 410 ms | 340 to 350 ms |
| From copying an image to having it saved | 400 to 420 ms | 450 to 475 ms |
| Starting the app and showing the panel | 0.72 to 1.32 s | 0.32 to 0.58 s |

- The panel counts as open when macOS lists its window on screen, not when its
  last pixel is drawn.
- Version 2 loads the whole history. Version 1 showed the first 200 items.
- Memory is the physical footprint that Activity Monitor shows. For version 2 it
  adds the three WebKit helpers, which are most of it.
- Both look at the clipboard about twice per second, because macOS does not report
  changes. That wait is most of the time until a copy is saved. Images take
  slightly longer in version 2.
- The first start of version 2 took 1.2 s, because it also imported the data.
- One round of version 1 is left out of the opening times: the panel answered out
  of step and gave a false 0.7 ms.
- The memory of version 2 is from the final code. A first measurement gave 230 MB
  in the main process after the large images. Reading images in parts and
  returning unused memory left it at 41 MB.

## Real use

The packaged apps, with the Accessibility permission. A small app pressed the real
keys and received the paste. The Mac was busy with other work, with a load of 33 to
95, so these times are longer than the ones above. 1.9.0 ran before and after the
last round of 2.0.0.

| | 1.9.0 | 2.0.0 |
| --- | --- | --- |
| From the shortcut to the panel, median of 15, by round | 93, 112 ms | 46, 31, 35 ms |
| From `⏎` to pasted, median of 8, by round | 272, 273 ms | 229, 227, 230 ms |
| The same, with an image of 2560 × 1600 | 1,084, 741 ms | 226, 253, 261 ms |

- Version 2 waits 200 ms before it pastes, so the other app can get the focus back.
- Version 2 pasted a text, a link, an image, one file and four files, also with
  `⌘2` and over a full-screen app. One of its 15 searches pasted nothing: the app
  never registered the key. It did not happen again and its cause is not known.
- Version 1 pasted nothing after two of the searches, in both rounds. The cause was
  not investigated, and it could be the test.

## The core

The same operations without a window, in release mode. Medians of 7 to 40 runs.

| | 1.9.0, Core Data | 2.0.0, SQLite |
| --- | --- | --- |
| Load 1,000 items | 4.95 ms | 2.96 ms |
| Search in 1,000 items | 4.64 ms | 2.18 ms |
| Save a copied text | 0.32 ms | 0.08 ms |
| Make a backup | 27.3 ms | 7.8 ms |
| Load and compare two backups | 15.7 ms | 2.1 ms |

## Size

| | 1.9.0 | 2.0.0 |
| --- | --- | --- |
| App | 4.8 MB | 8.9 MB |
| ZIP | 2.5 MB | 4.4 MB |

Version 2 includes its own SQLite and the interface.
