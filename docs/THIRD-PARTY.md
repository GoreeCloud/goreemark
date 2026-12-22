# Dependency provenance and review

| Document control | Value |
| --- | --- |
| Internal document revision | rev.1 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-12T17:27:01+00:00 |

Cargo.lock pins crates.io registry checksums. Local package manifests inspected:
- pulldown-cmark 0.13.6 and pulldown-cmark-escape 0.11.0 — MIT; https://github.com/raphlinus/pulldown-cmark
- bitflags 2.13.2 — MIT OR Apache-2.0; https://github.com/bitflags/bitflags
- memchr 2.8.4 — Unlicense OR MIT; https://github.com/BurntSushi/memchr
- unicase 2.10.0 — MIT OR Apache-2.0; https://github.com/seanmonstar/unicase

Only parser HTML feature enabled; no vendored code, no binary distribution. Retain complete upstream notices and license texts in any distributed artifact as applicable. Registry checksum and manifest inspection are not independent upstream source review or vulnerability clearance. Current advisory scan, upstream issue review, full CommonMark/GFM fixture qualification and distribution notice verification remain required before release. No production installation.

Initial offline lock resolution failed because pulldown-cmark-escape was missing from the local cache. Fetched exact locked registry dependencies through Cargo, then all local builds/tests ran offline. No dependency or registry verification bypass.
