# GoreeMark — Change log

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.2 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-23T18:40:39+00:00 |

Development versions only. Nothing here is a release, and each entry links to its details instead of repeating them.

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
