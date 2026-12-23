# GoreeMark — Planned features

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.1 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-23T07:07:28+00:00 |

Nothing in this list is implemented. Order shows priority, not a date. Work is tracked in GMD-002 in the owner's Task Projects.

| Priority | Feature | Depends on | Accepted when |
| --- | --- | --- | --- |
| 1 | Tables and formatting parity on Android | dev.40 merged | GoreeCloud Viewer shows the same tables as desktop, tested in an emulator and on a phone |
| 2 | Packages, encrypted files and signatures on Android | Key handling design for Android | The same files open or are refused exactly as on desktop |
| 3 | Lists with real structure in the native viewer | Model addition | Nested and task lists keep their levels, with accessibility checks |
| 4 | Signatures for encrypted records and catalogs | Signed history | Tampering, wrong keys and reordering are refused |
| 5 | Key expiry, revocation and several recipients | Signed history, encryption | Written trust rules with tests for each refusal |
| 6 | One parser source in Codi | Codi roadmap Phase 3 | Matching results on Android, web and Linux, with a real Android device |
| 7 | Web viewer | Security review of a local WASM build | No network access needed, and results match desktop |

Longer-term ideas such as equations, citations, themes, templates and wider import are listed in [FEATURES.md](FEATURES.md). They have no accepted design yet.
