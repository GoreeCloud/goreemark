# GoreeMark — Change log

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.4 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-23T21:15:27+00:00 |

Development versions only. Nothing here is a release, and each entry links to its details instead of repeating them.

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
