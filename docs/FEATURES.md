# GoreeMark — Features

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.20 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-23T07:07:28+00:00 |


**Development candidate:** versioned opt-in profile, CommonMark parsing, GFM-style table/strike/task subset, fixed callouts and native details, exact source readback, component byte spans, bounded inert HTML, and validate/inspect/render/source CLI. Not merged or released.

**Planned:** Markdown-like formatting, metadata, advanced layout and tables, typed variables, formulas, charts, equations, citations, media, links and transclusion, themes, reusable components, tabs, accordions, checklists, forms, educational quizzes and flashcards, safe local state, semantic diff, lossless editing, accessible fallbacks, optional portable package with assets and integrity, import/export with loss reporting, CLI, language server, native and WASM SDKs.

Candidate extensions: .gmd and .gmdx. Proposed Rust core with typed AST and lossless concrete syntax tree; all technology choices subject to review. No executable scripts or external network access by default. Collaboration, search and sync belong to applications, not the file format itself.

Local tests cover the limited development profile; full conformance, integration, hosted checks and release are separate gates.

## Experimental source structure (dev.2)
Parent-linked event index, complete byte partition, guarded body edits and optional strict metadata are implemented in the library. The CLI structure command reports node types and offsets without metadata values. The new CommonMark comparison harness distinguishes exact, equivalent and policy-sensitive output; no full conformance claim. Full editable CST, general metadata, packages, and host integrations remain open.

## Experimental calculation engine (dev.3)
Restricted opt-in gmd:calc fences provide immutable scoped variables, checked i64 arithmetic, Boolean logic, comparisons and typed conditional results; output is escaped text. See examples/budget.gmd and docs/SPECIFICATION.md. No arbitrary execution, floating-point/decimal, reactive state or cross-block variables. No release.

## Structured visual components (dev.4)
Experimental typed tables, nonnegative integer bar charts with exact numeric fallback, native progress and answer-reveal quizzes. See examples/learning-dashboard.gmd and docs/SPECIFICATION.md. Fixed markup, escaped text, strict schemas and bounds; no reactive state or external resources. No release.

## Portable document packages (dev.5)
Experimental stored-only canonical ZIP32 GMDX v1, SHA-256 manifest, bounded resource packaging and fully validated stdout-only entry retrieval. See PACKAGE.md.
No signatures, encryption, automatic resource resolution or general ZIP import. Rust 1.99 baseline; 1.99.1 tested. No release.

## Package-local static images (dev.6)
Explicit gmd:image with resource, required alt and optional caption; standalone text fallback, package-aware restricted PNG decoding/re-encoding, bounded embedded data image output and no external fetch. See examples/embedded-image.gmd and tools/check_media.py. No general media or SVG/audio/video support, signatures, release or independent accessibility certification.

## Declarative layouts (dev.7)
Text-only columns, grids, cards and sections; typed strict schemas, fixed hash-authorized CSS, responsive stacking and print-media rules. See examples/layouts.gmd and tools/check_layout.py. No custom CSS, nested rich content, independent visual/accessibility certification or release.

## Local reactive forms (dev.8)
Typed integer, slider, checkbox, text and choice declarations; local library sessions with atomic input validation and recomputation, conditional values, reset and CLI react/react-session. HTML export remains inert with default-value preview. See examples/reactive-budget.gmd and tools/check_reactive.py. No browser/native graphical controls, persistence or external transmission.

## Detached GMDX authentication (dev.9)
Explicit OpenSSH SSHSIG v1 / Ed25519 / SHA-512 verification with caller-trusted public key and fixed namespace. Authenticated verify, render and retrieval use the same validated archive snapshot. Signing via independently authorized external OpenSSH signer; no private-key custody, default trust or encryption. See docs/AUTHENTICATION.md in the repository. Existing unsigned commands remain integrity-only.

## Confidential packages (dev.10)
Standard binary age v1 encryption over exact canonical GMDX bytes; classic X25519 recipient compatibility, bounded complete decryption before output, recovery recipient and explicit detached-signature-authenticated rendering. See docs/CONFIDENTIALITY.md. No new production keys, password/plugin/SSH recipient support, post-quantum qualification or integrated vault lifecycle.

## Native local form host (dev.11)
Versioned bounded JSON-lines form-host bridge and a native Qt Quick 6.12.0 Linux development host for five typed controls, calculation results, transactional rollback and reset. See docs/HOST.md for build, protocol, trust boundary and test instructions. Inert HTML export unchanged; full rich document rendering, authenticated/encrypted graphical opening, state persistence, platform qualification and release remain outstanding.

## Native structured viewer (dev.12)
Bounded source-order typed presentation, plain source and verified GMDX with explicit signed mode, normalized embedded PNG, native visual components and independent form navigation. See VIEWER.md for scope, trust, protocol and test limitations. Rich inline rendering, encrypted graphical opening and full viewer/editor qualification remain open.

## Native viewer fidelity and encrypted opening (dev.13)
Typed inline runs support bold, italic, strike-through and inline code, with escaped fixed native markup. Explicit encrypted and signed-encrypted native opening reuse bounded age and SSHSIG admission; no plaintext file created by the viewer, no unsigned fallback in authenticated mode. See docs/VIEWER.md. Full editor, broader fidelity, platform key lifecycle, MIPS and release qualification remain open.

## dev.14 guarded adoption
Byte-oriented static preview SDK with explicit five-mode trust, reversible compatible Markdown subset with parser-event and inert HTML equivalence, revision-guarded editable source candidate. See ADOPTION.md. No graphical editing, atomic save, broader conversion, Android runtime or Candidate cutover.

## dev.15 native source editing
Linux Qt Quick source editor with debounced static preview, undo/redo and explicit new-copy saving through bounded revision checks, staged fsync, exclusive publication and readback. LF-only GUI source, no in-place overwrite, encrypted editing, crash recovery or production adoption. See EDITOR.md.

## dev.16 explicit recovery and unsaved changes
Native dirty close protection and confirmed recovery restoration; bounded integrity-checked plaintext recovery records, exclusive new-copy publication. No automatic journal, crash/power-loss qualification, encrypted recovery or in-place save. See EDITOR.md.

## dev.17 confidential recovery and newline preservation
Explicit age-encrypted recovery CLI, ciphertext-only publication and exact recovery validation; uniform LF/CRLF native source editing with original-byte revision and original newline convention preserved. See EDITOR.md. No graphical encrypted recovery, automatic journal, in-place saving or Candidate adoption.

## dev.18 native confidential recovery
Explicit encrypted recovery dialogs, trusted public recipients and private identity file selection, with revision-bound restoration and no automatic fallback. See EDITOR.md. Automatic checkpoints and full key lifecycle remain outstanding.

## dev.19 opt-in encrypted checkpoints
Session-only automatic recovery of changed unsaved drafts, explicit trusted local destination and recipients, bounded interval and 16-copy limit. No automatic deletion or overwrite. See EDITOR.md.

## dev.20 explicit revision history
Validated plaintext revision snapshots, canonical record and source digests, native snapshot creation, CLI inspection, bounded comparison and exclusive exact-byte restoration. See EDITOR.md. No automatic history catalog, encrypted snapshots, in-place replacement or Candidate promotion.

## dev.21 native selected-record history
Native revision inspection, changed-span comparison summary and exact new-copy restoration. See EDITOR.md. No history catalog, full text diff, encrypted revisions or in-place replacement.

## dev.22 bounded visual revision comparison
Native literal source comparison with exact line alignment, added/removed markers, line numbers and explicit terminators; bounded summary-only fallback. See EDITOR.md. No encrypted revisions or in-place replacement.

## dev.23 confidential revision history
Explicit age-encrypted validated revision snapshots, metadata inspection, bounded comparison and deliberately selected plaintext new-copy export. See EDITOR.md. Native encrypted history UI and transactional replacement remain outstanding.

## dev.24 native confidential history
Native explicit encrypted revision snapshot, inspection, bounded visual comparison and confirmed plaintext new-copy export. See EDITOR.md. No implicit downgrade, automatic catalog or in-place replacement.

## dev.25 experimental guarded local replacement
Explicit Linux CLI replacement for private local directories with cooperating writers, validated revision, verified new backup, atomic rename and readback. No general CAS, native in-place save, shared storage or power-loss qualification. See EDITOR.md.

## dev.26 interrupted-save qualification
Four actual controlled child-process termination cases on local ext4, exact source and backup readback, lock release and explicit subsequent transaction. See EDITOR.md. Native in-place save, power-loss and storage qualification remain outstanding.

## dev.27 interrupted-save inspection
Read-only explicit source, backup and optional staging-file classification against independently known old/new digests. No automatic recovery, deletion, provenance or durability claim. See EDITOR.md.

## dev.28 persistent save intent receipts
Explicit private canonical intent receipt published before backup and replacement, retaining expected byte digests and selected filenames; read-only receipt inspection and five controlled process-interruption cases. No completion, provenance or power-loss claim. See EDITOR.md.

## dev.29 receipt-bound stage recovery
Explicit private new-copy recovery from selected receipt, original or backup, and candidate stage; exact digests, document admission, no overwrite or cleanup. See EDITOR.md.

## dev.30 native interrupted-save recovery
Explicit receipt inspection, observed byte states, selected original/backup basis and confirmed non-overwriting plaintext recovery copy. See EDITOR.md. No automatic replay, cleanup or in-place saving.

## dev.31 experimental native guarded replacement
Explicit private local replacement, verified backup and intent receipt, exact revision rebinding and persistent uncertain-outcome fence. Save copy remains default. See EDITOR.md. No production storage or power-loss qualification.

## dev.32 verified save-copy binding
Save copy explicitly switches the editor to the verified new path and exact revision; original preserved, failure retains original binding. Subsequent guarded replacement targets only the copy. See EDITOR.md.

## dev.33 persistent revision catalogs
Explicit immutable private .gmdcat manifest of up to 32 selected plaintext revision records, separate metadata inspection and exact record verification. No automatic discovery, encrypted catalog or authenticated ancestry claim. See EDITOR.md.

## dev.34 native revision catalog management
Explicit native plaintext catalog creation, metadata display, separate listed-record verification and close-state clearing. See EDITOR.md. No automatic discovery, record mutation or authenticated ancestry.

## dev.35 confidential revision catalogs
Explicit age-encrypted .gmdcat.age for selected encrypted revision records, separate catalog and record identities, ciphertext pins, and explicit inspection/verification. See docs/EDITOR.md. No plaintext publication or authenticated ancestry claim.

## dev.36 native confidential revision catalogs
Native creation, metadata inspection and explicit record verification for encrypted .gmdcat.age catalogs, with separate catalog and record identities that are not remembered. See docs/EDITOR.md. No plaintext output, automatic discovery or authenticated ancestry.

## dev.37 stable document identity
Optional random document ID in the metadata header, with explicit assign, renew and remove commands. Revision inspection and comparison report it. Never added automatically; not proof of origin. See docs/SPECIFICATION.md and docs/EDITOR.md.

## dev.38 signed revision history
Verify a detached OpenSSH signature on one plaintext revision record, or an ordered history of signed records whose recorded parents link. Trust comes only from public keys the user supplies. Unsigned history still works and stays labeled as not authenticated. See docs/AUTHENTICATION.md.

## dev.39 document identity and signed history in the editor
Save a new copy with a document ID added, replaced or removed, and verify a whole signed history in the native editor. Originals are never changed. See docs/EDITOR.md.

## dev.40 Markdown tables in the document model
Plain Markdown tables now reach the native viewer and other SDK consumers as real tables with column alignment and styled cells, instead of lines of text with bars. See docs/VIEWER.md.
