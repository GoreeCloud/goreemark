# GoreeMark repository guidance

| Document control | Value |
| --- | --- |
| Internal document revision | rev.2 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-14T11:30:28+00:00 |

The repository owns format specification, Rust engine, fixtures and implementation evidence. Canonical ecosystem plans remain in the owner's authorized OpenCloud records; OpenCloud Task Projects owns interim work management under the December 14, 2026 founder directive; Plane authority is historical. Follow the current canonical Directive.md. Keep private records and credentials outside public history. Read docs/SPECIFICATION.md before changes.

Use cargo fmt --all -- --check; cargo clippy --locked --offline --all-targets -- -D warnings; cargo test --locked --offline; cargo build --locked --offline. On CI use --locked with approved registry fetch. Keep exact lockfile and dependency provenance, review licenses/advisories, use synthetic inputs. No arbitrary code execution, implicit external fetch, path traversal or data sync. Preserve source bytes; do not silently reinterpret Markdown. Add positive and denial tests. Protect main, use draft PRs with exact-revision evidence, independent review and no direct push. No release/installation or claims of platform qualification without evidence. MIPS applicability must be assessed at product and component levels.
