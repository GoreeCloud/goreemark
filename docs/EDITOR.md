# Native source editor — experimental dev.15

Linux Qt Quick 6.12.0 source editor, separate from read-only viewer. Build with the existing native/CMakeLists.txt and exact Rust engine. No new dependencies.

```sh
cargo +1.99.1 build --release --locked
cmake -S native -B /absolute/private/build -DCMAKE_PREFIX_PATH=/absolute/Qt/6.12.0/gcc_64 -DCMAKE_BUILD_TYPE=Release
cmake --build /absolute/private/build
/absolute/private/build/goreemark-editor /absolute/engine /absolute/document.gmd
```

Use a trusted absolute engine and source path. Only valid opted-in plain GoreeMark source with LF endings (no CR or U+2028/U+2029) is admitted to the graphical editor to avoid silent Qt newline normalization. No package, encrypted document, Markdown or metadata header editing. The editor displays exact admitted source in a native TextArea, supports undo/redo and validates edits after a 250 ms debounce through a dedicated one-shot Rust process with a five-second deadline, reduced environment and no shell. The preview reuses the typed native DocumentView with forms disabled (static preview); invalid and stale drafts are cleared from preview. The native UI is responsive in two columns or stacked; full AT, keyboard/focus, dark mode, zoom and compact device qualification remain open. There is no automatic recovery journal, autosave, persistent undo, file-open chooser or rich visual editing yet. Save only explicit new copies.

## Linux editor CLI

- editor-open ABSOLUTE_FILE: bounded JSON with source, SHA-256 revision and typed preview.
- editor-preview ABSOLUTE_FILE EXPECTED_SHA256: reads bounded draft bytes from stdin, validates original revision, unchanged profile/metadata header, and native preview model; JSON preview.
- editor-save-as ABSOLUTE_FILE EXPECTED_SHA256 NEW_ABSOLUTE_GMD: reads the draft from stdin and publishes a new file only after validation. Existing destination, original path, symlink, invalid source, unsupported newline representation or stale revision are denied. Success JSON only after readback and directory fsync.

Linux save-as requires a trusted local destination directory supporting hard links and directory fsync. Create exclusive same-directory mode 0600 staging file, write/sync/read back, re-read original revision, create destination via hard link (no replacement), verify destination bytes, remove staging name, sync directory. Neither original nor existing destination is overwritten. On post-publication uncertainty, inspect destination before retry; never automatically remove a published copy. Cleanup is best effort on ordinary failure; abrupt process death can leave a private staging file. No guarantee against concurrent source change after final revision check, hostile directory/path substitution, unsupported filesystem semantics, or power-loss recovery. Do not use for in-place atomic replacement, network storage or confidential key material. No production data used. Source is read only; no automatic sync or network.

## Evidence

Local Qt Test uses actual native TextArea and release-profile engine, verifies keyboard editing, undo/redo, invalid draft denial, recovery through undo, save copy and existing-destination denial. Independent Python test covers original SHA-256, exact source, preview, invalid/newline/size denial, private copy, no overwrite, stale revision, symlink refusal, concurrent exclusive publication and staging cleanup. Core hosted CI runs the independent CLI test, not Qt UI. Existing parser and package trust boundaries unchanged. Candidate, independent review, MIPS, Android, transactional replacement and crash recovery remain outstanding.

## dev.16: unsaved changes and explicit recovery

The editor tracks the exact current draft against the original source or last confirmed saved copy. A normal close while dirty opens a keep-editing/discard confirmation; a busy engine operation blocks closing. Explicitly discarding does not write anything. Saving a verified new document copy clears dirty only for that exact text. A recovery copy never clears dirty. The recovery notification persists across preview validation until the draft changes or a document copy is saved. Forced termination, OS shutdown and hardware failure are not covered by this close guard.

Recovery copy and Restore actions use explicit file selection. Recovery records contain plaintext draft content and source revision, not credentials or a stored source path. Choose a trusted private local directory; never use a shared or automatically synchronized location for sensitive drafts. The editor does not choose a directory automatically or enumerate recovery files. An existing destination is never replaced. Restoration is confirmed before replacing the in-memory draft, and the record's source revision must match the open session. A mismatched or malformed recovery leaves current draft text unchanged. Recovered drafts undergo the normal validation; temporarily invalid syntax is allowed in a recovery record, but cannot be saved as a document until admitted. No automatic overwrite or authentication claim. Persistent undo history is not restored.

```sh
goreemark editor-checkpoint EXPECTED_SHA256 /absolute/new.gmdrecover < draft.txt
goreemark editor-recover /absolute/new.gmdrecover
```

The checkpoint command accepts a caller-supplied lowercase 64-character source SHA-256 and up to 256 KiB UTF-8 draft text, with LF endings and no control characters other than LF/TAB (no U+2028/U+2029). It does not need to reopen the original, so the draft can be preserved even after a source conflict. Version 1 canonical JSON has exactly kind=goreemark-recovery, version=1, revision, draft_sha256 and draft. Recovery data limited to 2 MiB; reader recomputes digest and canonical serialization and rejects noncanonical/altered records. SHA-256 detects accidental corruption, not malicious replacement or signer identity. No encryption. CLI recover returns the source revision and literal draft JSON, not a validated document or a write operation. To recover from a changed/missing original, inspect explicitly and reconcile manually; GUI refuses different-revision restoration. Do not emit recovery content to logs or public repositories.

Recovery copies reuse the exclusive mode-0600 staged file, fsync, readback, hard-link publication and parent fsync implementation; no replacement. Same trusted-path, filesystem, crash and power-loss limitations as save-as. This is an explicit persistent checkpoint, not automatic crash recovery. No automatic deletion of saved recovery copies; user controls retention. Encrypted recovery, revision histories and in-place transactional saving remain outstanding.

Local actual Qt editor window tests cover native TextArea edit/undo/redo, invalid draft checkpoint/restore, different revision rejection without draft loss, dirty close cancellation, clean close after save and explicit discard. Test drives control methods/handlers, not full manual file dialogs. Independent tools/check_recovery.py verifies malformed/corrupt/noncanonical/duplicate-field records, invalid UTF-8, bounds and control denial, symlink and collision denial, private permissions, concurrent exclusive creation and exact source preservation. Existing editor and native form regressions and editor startup passed. No new dependencies.
