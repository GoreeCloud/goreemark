# GoreeMark — Integrations

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.1 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-23T07:07:28+00:00 |

No integration here is in production.

## Platform systems

| System | Status |
| --- | --- |
| GoreeCloud UI | Partial. The Linux viewer and editor use fixed GoreeCloud colors; the shared component library is not used and not qualified |
| GoreeCloud Mesh | None. Opening local files needs no Mesh connection |
| GoreeCloud Identity | None. Document signatures use separate OpenSSH keys and are not sign-in |
| Open Sync | None. GoreeMark never syncs files; an application would do that |
| Wardveil | None. File limits and refusal rules exist here, but no findings are reported to Wardveil |
| GoreeShield | None. The software makes no network requests and sends no telemetry |

Missing required integrations block Anchor status.

## Products that use GoreeMark

| Product | Interface | Status |
| --- | --- | --- |
| GoreeCloud Viewer for Linux | Native viewer components and engine process | Development; pinned to dev.13 |
| GoreeCloud Viewer for Android | Rust library through a small bridge | Development; read-only `.gmd`, pinned to dev.39 |

## Interfaces and third-party parts
- `goreemark::sdk::preview` for static models: see [ADOPTION.md](ADOPTION.md).
- Host commands with JSON lines for interactive viewing: see [HOST.md](HOST.md) and [VIEWER.md](VIEWER.md).
- Signatures use OpenSSH, encryption uses age, and the desktop programs use Qt. Licenses and reviews are in [THIRD-PARTY.md](THIRD-PARTY.md).

## Boundaries
Documents are data. They cannot run code, open links or request files. Keys and identities are chosen explicitly by the user and are never stored in a document.
