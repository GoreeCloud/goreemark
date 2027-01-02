# GoreeMark — Change log

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.13 |
| External document version | 0.1.0 (draft) |
| Last edited | 2027-01-02T02:39:25+00:00 |

Development versions only. Nothing here is a release, and each entry links to its details instead of repeating them.

## 0.1.0-dev.51 — 2027-01-02
- Added: the Linux viewer and editor follow the larger text of the desktop, up to twice the usual size, also while they are open. Every page, panel, question and menu makes room for it. See [EDITOR.md](EDITOR.md#larger-text-dev51).
- Fixed: without a graphics card, a sign that had been scrolled out of a list was still painted over the bar below. Signs are small pictures now instead of Qt shapes.
- Compatibility: at the usual text size the screens are unchanged. The engine, its commands and documents are unchanged. `DocumentView` and `FormView` have a new property `textSize`; other hosts that do not set it see no change.

## 0.1.0-dev.50 — 2026-12-27
- Added: a page model for web apps, with the level of headings, nested lists, tick boxes, where links lead, and the source bytes of every part (`src/page.rs`). It comes with a WebAssembly module that imports nothing. See [web/README.md](../web/README.md).
- Added: `Document::parse_extended` reads a file without the profile marker with tables, strikethrough and tick boxes, as most Markdown is written.
- Added: the feature `programs`, on by default, holds signing, encryption, new identities, saving and, with `packages`, `.gmdx` packages. Without it the engine has no keys, no randomness and no files; the module for web apps is built that way.
- Compatibility: the existing commands, models, records and the Linux programs are unchanged. `Document::parse` reads every file as before.

## 0.1.0-dev.49 — 2026-12-27
Found while trying the Linux editor in a GNOME desktop:
- Fixed: a name for a new file needs no ending any more. GNOME gives it back as it was typed, and the editor refused it. This covers every place where a new file is named.
- Fixed: the cursor and a selection stay where they are after a save and other work. They jumped to the end of the text.
- Fixed: the viewer and the editor start in dark colors on a dark GNOME desktop. They only followed a change while they were open.
- Fixed: closing a new document offers “Save and close” instead of “Save a copy and close”.
- Known: a larger text size of the desktop is not followed yet.
- Compatibility: the engine, its commands and documents are unchanged. The Qt D-Bus module, which Qt already used, is now linked directly.

## 0.1.0-dev.48 — 2026-12-27
- Added: an installation can carry its own Qt, so that the Linux viewer and editor start without a Qt SDK, on X11 and on Wayland. Off unless asked for. See [HOST.md](HOST.md#with-its-own-qt-dev48).
- Compatibility: the programs, the engine and documents are unchanged.

## 0.1.0-dev.47 — 2026-12-27
- Added: a new, empty document shows a small page in the preview. The signs of GoreeMark come over from the writing side and become its parts, once. It stays still when the desktop asks for less movement, and the first letter makes it go away. See [EDITOR.md](EDITOR.md#the-page-of-a-new-document-dev47).
- Compatibility: the engine, its commands, documents and records are unchanged. `DocumentView` and `FormView` are unchanged for other hosts.

## 0.1.0-dev.46 — 2026-12-26
- Added: Save updates the same file in the Linux editor, with one press or Ctrl+S. See [EDITOR.md](EDITOR.md#save-dev46).
- Added: the text from before each save is kept, the last 10 for each document. It can be compared, brought back, saved as a new file, deleted or switched off.
- Added: questions and notices when another program changed the file, when a save can't be done, and after a save that was stopped.
- Added: a short movement of the GoreeMark icon when a save has worked. It stays still when the desktop asks for less movement.
- Added: engine commands `editor-begin`, `editor-check`, `editor-save`, `editor-save-copy`, `editor-finish-save`, `editor-compare-file`, `editor-earlier-list`, `editor-earlier-open`, `editor-earlier-copy` and `editor-earlier-clear`.
- Changed: “Save a copy” is in More. “Save over the original” is gone from the editor; its commands stay in the engine.
- Fixed: Save pressed right after the last letter was ignored until the text had been checked. It now waits for the check.
- Fixed: a copy can be saved after another program changed or deleted the original.
- Dependency: rustix 1.1.7, for the step in which two files change places. See [THIRD-PARTY.md](THIRD-PARTY.md).
- Tests: the engine's save tests take turns. A helper process started by one test could briefly hold the folder lock of another, so a check sometimes failed without a fault in saving (December 27, 2026).
- Compatibility: existing commands, documents and records are unchanged. `DocumentView` and `FormView` are unchanged for other hosts.

## 0.1.0-dev.45 — 2026-12-26
- Changed: the Linux editor shows saved versions, lists, recovery, cut-short saves and document details in a panel beside the text, in plain words, instead of in separate dialogs. See [EDITOR.md](EDITOR.md#panels-dev45).
- Added: checking a list of versions says which version changed, is missing or cannot be read. New commands: `editor-catalog-states` and `editor-catalog-states-encrypted`.
- Changed: “Save over the original” suggests free names for the backup and the safety note.
- Compatibility: existing commands, documents and records are unchanged. `DocumentView` and `FormView` are unchanged for other hosts.

## 0.1.0-dev.44 — 2026-12-23
- Changed: the Linux editor has one slim toolbar, and the text gets the rest of the window. Rare commands are in a menu (F10). See [EDITOR.md](EDITOR.md#screen-dev44).
- Added: Write, Both and Read views, dark colors, and Ctrl+S to save.
- Fixed: letters typed while the editor checked an earlier draft could be lost.
- Fixed: the preview no longer goes blank with every letter.
- Changed: the editor and the start screens use the colors of the GoreeMark icon.
- Compatibility: commands, documents and records are unchanged. `DocumentView` and `FormView` are unchanged for other hosts.

## 0.1.0-dev.43 — 2026-12-23
- Added: the Linux editor starts a new document from its start screen (button or Ctrl+N). It has no file until the first save. See [EDITOR.md](EDITOR.md#new-documents-dev43).
- Added: engine commands `editor-new`, `editor-new-preview` and `editor-new-save`.
- Compatibility: existing commands, documents and records are unchanged.

## 0.1.0-dev.42 — 2026-12-23
- Added: GoreeMark's approved icon, Living Page, on the windows of the Linux viewer and editor. See [HOST.md](HOST.md#icon-and-start-screen-dev42).
- Added: application menu entries for both programs, and a start screen where a person chooses a document.
- Added: both programs open a document given alone, with the engine installed beside them.
- Added: a CMake install step for the programs, the engine, the menu entries and the icon. It needs a named engine file.
- Compatibility: every earlier command line still works. The programs now need the Qt SVG module. No file type is registered.

## 0.1.0-dev.41 — 2026-12-23
- Fixed: the native viewer names notes, tips, warnings and details. Before, their text appeared without saying what it was. See [VIEWER.md](VIEWER.md).
- Added: dark colors in the native viewer and in forms, following the desktop.
- Changed: a slim line replaces the large colored headers. The trust statement stays in sight.
- Fixed: text breaks between words where possible, not inside them.
- Compatibility: the document model and the engine commands are unchanged. A host can set `dark` on `DocumentView` and `FormView`.

## 0.1.0-dev.40 — 2026-12-23
- Added: Markdown tables are typed tables in the viewer model, with alignment and styled cells. See [VIEWER.md](VIEWER.md).
- Added: the native viewer shows tables as a grid when there is room.
- Compatibility: a program that read table rows from `text` blocks must now read `table` blocks. Declared `gmd:table` blocks are unchanged.
- Added: this file and the other standard repository documents.

## 0.1.0-dev.36 to dev.39 — 2026-12-22
- dev.39: document identity and signed history in the editor.
- dev.38: signed revision history. See [AUTHENTICATION.md](AUTHENTICATION.md).
- dev.37: optional document identity. See [SPECIFICATION.md](SPECIFICATION.md).
- dev.36: native management of confidential revision catalogs. See [EDITOR.md](EDITOR.md).

## Earlier versions
Versions dev.1 to dev.35 are described by version in [FEATURES.md](FEATURES.md). Their exact changes are in the merged pull requests.
