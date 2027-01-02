# GoreeMark

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.18 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-27T15:38:19+00:00 |


**Simple to write. Powerful to render.**

GoreeMark is a proposed open, human-readable UTF-8 document markup language and portable package format. It aims to combine familiar Markdown authoring with rich layout, declarative components, safe interactivity, accessible rendering and portable conversion.

**Development status:** experimental Rust core candidate; no official release. See [the experimental specification](docs/SPECIFICATION.md). Names and file extensions remain provisional.

Candidate formats: .gmd plain text and .gmdx self-contained archive. Local operation must not require an account or network. Arbitrary code execution and automatic external requests are excluded by default.

Read the [objectives](docs/OBJECTIVES.md), [roadmap](docs/ROADMAP.md), [implemented features](docs/IMPLEMENTED%20FEATURES.md), [planned features](docs/PLANNED%20FEATURES.md), [integrations](docs/INTEGRATIONS.md) and [change log](docs/CHANGELOGS.md).

Original project source is licensed under [Apache-2.0](LICENSE). Third-party rights and dependencies will be reviewed before adoption.

## Run locally

    cargo build --locked
    cargo run --locked -- validate examples/family-learning.gmd
    cargo run --locked -- inspect examples/family-learning.gmd
    cargo run --locked -- render examples/family-learning.gmd > example.html
    cargo run --locked -- source examples/family-learning.gmd

Render output is deliberately inert; external links/images are labels, and component bodies are literal text. Never redirect onto the input file. No package or sync support. See [dependency record](docs/THIRD-PARTY.md).

## Experimental source structure (dev.2)
Parent-linked event index, complete byte partition, guarded body edits and optional strict metadata are implemented in the library. The CLI structure command reports node types and offsets without metadata values. The new CommonMark comparison harness distinguishes exact, equivalent and policy-sensitive output; no full conformance claim. Full editable CST, general metadata, packages, and host integrations remain open.

## Experimental calculation engine (dev.3)
Restricted opt-in gmd:calc fences provide immutable scoped variables, checked i64 arithmetic, Boolean logic, comparisons and typed conditional results; output is escaped text. See examples/budget.gmd and docs/SPECIFICATION.md. No arbitrary execution, floating-point/decimal, reactive state or cross-block variables. No release.

## Structured visual components (dev.4)
Experimental typed tables, nonnegative integer bar charts with exact numeric fallback, native progress and answer-reveal quizzes. See examples/learning-dashboard.gmd and docs/SPECIFICATION.md. Fixed markup, escaped text, strict schemas and bounds; no reactive state or external resources. No release.

## Portable document packages (dev.5)
Experimental stored-only canonical ZIP32 GMDX v1, SHA-256 manifest, bounded resource packaging and fully validated stdout-only entry retrieval. See [package specification](docs/PACKAGE.md).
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

## Proposed file discovery
See [FORMAT-DISCOVERY.md](docs/FORMAT-DISCOVERY.md) for proposed local MIME identifiers and private database validation. No system registration.

## Guarded adoption tools (dev.14)
See [ADOPTION.md](docs/ADOPTION.md) for the shared byte-oriented preview API, reversible compatible Markdown import/export and revision-guarded editing candidates. No production migration or graphical editor.

## Native source editor (dev.15)
See [EDITOR.md](docs/EDITOR.md) for Linux Qt editing, live static preview, undo/redo and verified non-overwriting save-as. No in-place or encrypted editing.

## Explicit recovery (dev.16)
Native unsaved-change protection, private recovery copies and confirmed restoration of draft text, including temporarily invalid drafts. See [EDITOR.md](docs/EDITOR.md). No automatic journal or encrypted recovery.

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

## dev.41 labels and dark colors in the native viewer
Notes, tips, warnings and details say what they are, and documents and forms follow a dark desktop. See docs/VIEWER.md.

## dev.42 icon and start screen
The Linux viewer and editor show the approved GoreeMark icon and can start from the application menu, with a screen to choose a document. See docs/HOST.md.

## dev.43 new documents
The Linux editor can start a new document. It has no file until the first save, and saving never replaces an existing file. See docs/EDITOR.md.

## dev.44 a clear editor screen
The Linux editor gives the text most of the window, with one toolbar, a command menu, three views and dark colors. Letters typed during a check are no longer lost. See docs/EDITOR.md.

## dev.45 panels in plain words
Saved versions, lists, recovery and document details open beside the text in the Linux editor. Checking a list says which version changed or is missing. See docs/EDITOR.md.

## dev.46 Save
Save updates the same file in the Linux editor. The last 10 earlier texts are kept on this computer, another program is never written over silently, and a stopped save loses no text. See docs/EDITOR.md.

## dev.47 page of a new document
A new, empty document in the Linux editor shows how the signs of GoreeMark become a page. It plays once and stays still when the desktop asks for less movement. See docs/EDITOR.md.

## dev.51 larger text
The Linux viewer and editor follow the larger text of the desktop, up to twice the usual size. See docs/EDITOR.md.
