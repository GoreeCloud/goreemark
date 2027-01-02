# Native source editor — experimental dev.15

Linux Qt Quick 6.12.0 source editor, separate from read-only viewer. Build with the existing native/CMakeLists.txt and exact Rust engine. No new dependencies.

```sh
cargo +1.99.1 build --release --locked
cmake -S native -B /absolute/private/build -DCMAKE_PREFIX_PATH=/absolute/Qt/6.12.0/gcc_64 -DCMAKE_BUILD_TYPE=Release
cmake --build /absolute/private/build
/absolute/private/build/goreemark-editor /absolute/engine /absolute/document.gmd
```

Since dev.42 the editor also starts from the application menu with a start screen. See [HOST.md](HOST.md#icon-and-start-screen-dev42).

Use a trusted absolute engine and source path. Only valid opted-in plain GoreeMark source with uniform LF or CRLF endings is admitted. Mixed endings, bare CR and U+2028/U+2029 are rejected to avoid silent normalization. No package, encrypted document, Markdown or metadata header editing. The editor displays exact admitted source in a native TextArea, supports undo/redo and validates edits after a 250 ms debounce through a dedicated one-shot Rust process with a five-second deadline, reduced environment and no shell. The preview reuses the typed native DocumentView with forms disabled (static preview); invalid and stale drafts are cleared from preview. The native UI is responsive in two columns or stacked; full AT, keyboard/focus, dark mode, zoom and compact device qualification remain open. There is no automatic recovery journal, autosave, persistent undo, file-open chooser or rich visual editing yet. Save only explicit new copies.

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

## dev.17: confidential recovery and newline preservation

The Linux CLI can explicitly encrypt the existing canonical recovery record using the established standard binary age v1 classic X25519 profile. It does not turn a draft into a package or a valid document.

```sh
goreemark editor-checkpoint-encrypted EXPECTED_SHA256 /absolute/new.gmdrecover.age RECIPIENT < draft.txt
goreemark editor-recover-encrypted /absolute/new.gmdrecover.age /absolute/private-identity
```

One to eight explicit classic recipients; duplicate, malformed or unsupported recipients are denied. Use independently trusted recipients and a private regular identity file with no group/other access. No automatic identity discovery or production key enrollment. The checkpoint stages ciphertext only and publishes a new mode-0600 file through the existing exclusive, synced and read-back publication path. The original draft and recovery framing remain bounded. Decryption fully reads the authenticated payload and validates canonical recovery framing before stdout. Ordinary package admission remains separate; decrypted recovery bytes are not a GMDX package. The plaintext recovery command never silently decrypts, and the encrypted command never falls back. Standard age is recipient confidentiality and integrity, not sender authentication. Zeroizing selected buffers does not guarantee removal of JSON, Qt, swap or other copies. CLI restore emits literal draft JSON to stdout: use a trusted private consumer; never log it. No plaintext output file is created by the encryption command. Existing plaintext graphical recovery is unchanged, explicitly labeled; graphical encrypted recovery, automatic journal, encrypted key lifecycle and post-quantum qualification remain outstanding.

The editor now normalizes a uniform CRLF original to LF only in the in-memory editing representation, retaining the exact original-byte SHA-256 revision. Preview and save re-encode LF draft text to the original newline convention before guarded header/body validation. The editor displays the convention. Unchanged copies preserve every byte; edited copies preserve the selected convention including header bytes. Encoded size is bounded after expansion. Mixed LF/CRLF, bare CR and Unicode line separators are refused, not converted. Recovery draft text remains LF with the source revision binding; restore in a matching session then saves using that original's convention. A manually supplied CRLF draft to editor-preview/save-as is rejected: those commands accept editor-representation LF text.

Independent tools/check_private_recovery.py validates two-way standard age interoperability, two recipients, corrupted/truncated/appended ciphertext, wrong and permissive identities, invalid/duplicate recipients, canonical framing, no-overwrite, no plaintext stage and package type separation. Expanded editor CLI tests cover byte-identical CRLF copies, CRLF edits, mixed/bare CR denial and existing LF regression. No automatic recovery or in-place overwrite.


## dev.18: native encrypted recovery

The editor exposes separate Plain recovery, Restore plain, Encrypted recovery and Restore encrypted actions. For encrypted creation choose a fresh local .gmdrecover.age destination and enter one to eight independently trusted classic age public recipients separated by whitespace. The controller validates local path, bounded recipient input and duplicate keys, then passes public recipients to the existing bounded CLI; the engine validates canonical recipient encoding and performs encryption. No private key is needed for creation. For restore select a local encrypted recovery and a private regular identity file and explicitly confirm replacement of the in-memory draft. The core enforces private identity permissions, authenticates the complete ciphertext and verifies recovery framing. The controller checks the exact original source revision before replacing draft text. Failures preserve draft text and previously valid preview state for recovery operations. No automatic plaintext fallback, discovery, persistence of selected keys, credential values in arguments or document overwrites. Public recipients and identity paths are process arguments; decrypted text remains in process and UI memory. No protected-memory, signer identity, automatic checkpoint, forced-exit, power-loss, or key lifecycle qualification.

Qt tests exercise actual encrypted confirmation dialog button handlers, invalid draft creation and restoration, wrong identity, corrupt ciphertext, invalid recipient and mismatched revision denial, prior valid preview retention, LF and CRLF editor workflows, original byte preservation and separate independent age decryption of the saved recovery. Native OS file-picker selection is supplied programmatically; manual picker/AT qualification remains open. No new dependency or crypto implementation. Existing trusted-directory/path race limitations remain.


## dev.19: session-only automatic encrypted checkpoints

Automatic recovery is off by default. Enable it explicitly through the editor's Automatic recovery action, a trusted local directory, one to eight independently trusted classic age public recipients and a 10–300 second interval (default 60). No recipient or directory preference survives the editor session. The timer only considers a changed unsaved draft of the currently opened source, and skips clean, unchanged or busy states. It creates at most 16 exclusively published encrypted recovery records per activation, each with a fresh UUID filename. There is no directory scan, automatic deletion, document replacement, plaintext fallback or remote synchronization. A successful checkpoint does not clear the dirty indicator. Failure, invalid draft representation, unavailable directory, or the copy limit stops scheduling; inspect uncertain outcomes before re-enabling. Previously created copies remain under user control. Keep an independently usable identity and select a private trusted directory. Closing the application ends scheduling; this does not guarantee capture of edits after the last checkpoint, recovery after forced exit or power loss, or protected process memory. Existing revision-bound restoration still requires explicit selection and confirmation.

Native Qt verification exercised the actual 10-second timer and confirmation handler, then test-only timer pulses for the remaining copy-limit, unchanged draft, explicit stop and failure cases. Sixteen synthetic ciphertext files were independently decrypted and checked for distinct draft snapshots and the original revision; no failed-directory output or source changes. Manual recovery and native form regressions passed. Native folder picker selection was supplied programmatically. No new dependencies.

## dev.20: explicit validated revision history

Revision snapshots are distinct from recovery drafts. Use Revision in the native editor to explicitly confirm saving a new plaintext .gmdrev record of a valid draft, or use the Linux CLI:

```sh
goreemark editor-revision-snapshot /absolute/original.gmd EXPECTED_ORIGINAL_SHA256 /absolute/new.gmdrev < editor-lf-draft.txt
goreemark editor-revision-inspect /absolute/new.gmdrev
goreemark editor-revision-compare /absolute/left.gmdrev /absolute/right.gmdrev
goreemark editor-revision-restore /absolute/new.gmdrev EXPECTED_SNAPSHOT_SHA256 /absolute/restored.gmd
```

Snapshot creation validates the original exact byte revision, unchanged profile/metadata header, original newline convention and native model bounds. The original revision is checked again immediately before exclusive publication. Version 1 canonical JSON contains kind, version, parent, revision, source and record_sha256. The revision is the exact source SHA-256; the record digest covers canonical serialization of the other five fields. The parent is the original source digest recorded at creation, not evidence of a signed chain, timestamp, persistent document identity or authenticated authorship. Records are bounded to 2 MiB and source to 256 KiB. Admission checks canonical framing, both digests and document validity. No source paths or private identity values stored.

Inspect returns digest, parent, exact byte count, line count and newline convention, without source text. Compare selected records using exact line slices including line endings; report common prefix and suffix and remaining changed span sizes, same recorded parent and exact equality. This is a bounded linear-time summary, not a minimal multi-hunk diff, merge or semantic comparison. Restore requires the expected selected snapshot digest and publishes exact saved bytes to a new .gmd destination. It does not replace the original, change the editor session, or perform a merge. Snapshot creation leaves dirty state unchanged. Existing save-as and explicit exclusive publication safety limits (trusted local directories, final revision race, hard-link/fsync requirements and uncertain post-publication outcomes) apply.

Snapshots are plaintext and must be stored only in explicitly selected private trusted directories. Digests detect accidental corruption, not malicious replacement; no automatic discovery, scan, sync, deletion, catalog, authentication or encryption. For confidential drafts use the established encrypted recovery workflow instead. Native UI creation only; CLI inspect, compare and restore. Native history browser, encrypted snapshots, version DAG, transactional replacement and crash/power-loss qualification remain open.

Independent synthetic checks cover CRLF exact copies and edited versions, parent and record digest integrity, bounded comparison, incorrect revision, malformed/noncanonical records, stale original, invalid/oversize draft, symlink and collision denial, two competing writers with exactly one winner, and original byte preservation. Qt native editor test exercises snapshot confirmation and existing-file denial, unchanged dirty state and valid preview; native snapshot restored through the CLI matched the saved document byte-for-byte. Existing form tests and all core regression checks passed. No manual file-picker, native history comparison or Android qualification. No new dependencies.

## dev.21: native selected-record history panel

The native editor's Revision history action opens a dedicated local panel. Inspect a chosen .gmdrev record, view its revision and recorded parent digests, byte count, line count and newline convention, then optionally compare another chosen record. The panel presents exact equality, common prefix/suffix line counts and the two changed-span sizes, not a minimal or side-by-side text diff. All admission and comparison reuse the existing Rust CLI. Neither source content nor file paths are shown in the history summary. The panel does not scan directories or maintain a history catalog. Records are plaintext and not authenticated.

Restore inspected revision as new copy selects a new .gmd destination and passes the inspected source digest to the engine. The engine revalidates the record and digest before exclusive publication. A failed comparison or restore clears the selection so it must be inspected again. Original source and in-memory editor draft are unchanged; a successful restoration does not clear dirty state or rebind the session. The existing trusted-path and filesystem durability limitations remain. There is no overwrite, implicit history discovery, encrypted snapshot support or automatic merge.

Local Qt Test exercises the actual history panel, selected-record inspection, comparison summary, new-copy restoration, existing destination denial, corrupt record denial, nonlocal URL rejection and preservation of an unsaved valid draft. The restored CRLF bytes independently match the original. Test selects file URLs programmatically; full manual file-dialog, narrow-layout, AT and physical-device qualification remain outstanding. Previous manual editor and interactive form tests and all 117 Rust tests and sixteen independent CLI verification suites passed. No new dependency; hosted CI covers core checks, not this Qt suite.

## dev.22: bounded native visual revision comparison

The native selected-record history panel displays literal source lines with added, removed and unchanged markers, original line numbers on each side and explicit LF/CRLF/no-terminator labels. The existing summary-only CLI remains unchanged. The explicit source-bearing CLI is:

```sh
goreemark editor-revision-diff /absolute/left.gmdrev /absolute/right.gmdrev
```

Both records undergo the existing canonical framing, integrity and source admission. Compare exact line slices, including line terminators, omitting the shared outer prefix and suffix. Within the changed span use a bounded longest-common-subsequence alignment, with deterministic removal-first tie-breaking. Detail is complete for at most 512 combined lines and 128 KiB of combined changed-span source bytes. Beyond either limit return the verified summary only, no partial or misleading rows. Identical sources have no changed rows. The result includes literal source text; treat stdout as confidential where applicable, do not log it. The native panel uses plain text, not authored HTML, and visible +/− markers as well as color. No filesystem writes, merge, character-level comparison, automatic discovery or authenticated ancestry. Restore still uses the inspected revision and a new destination; current draft and original remain unchanged.

Independent synthetic checks verify multi-change exact reconstruction, literal markup, line numbering, identical sources, final newline changes, large-span fallback and malformed record denial. Native Qt history test verifies actual displayed rows, identical and large-span states, exact CRLF restoration, rejection and unsaved draft preservation. Existing editor and native form regressions, 117 Rust tests and 17 independent suites passed locally. A test delegate lookup was corrected to address the actual Repeater item. No new dependencies. Full manual dialog, accessibility, encrypted revision records, transactional replacement and Android remain unqualified.

## dev.23: explicit encrypted revision records

Validated historical revisions can now be stored as standard binary age v1 classic X25519 envelopes, with the separate .gmdrev.age suffix. They retain the existing canonical revision JSON and exact source/record digests. The existing plaintext revision commands are unchanged.

```sh
goreemark editor-revision-snapshot-encrypted /absolute/original.gmd EXPECTED_SHA256 /absolute/new.gmdrev.age RECIPIENT < editor-lf-draft.txt
goreemark editor-revision-inspect-encrypted /absolute/new.gmdrev.age /absolute/identity
goreemark editor-revision-diff-encrypted /absolute/left.gmdrev.age /absolute/left-identity /absolute/right.gmdrev.age /absolute/right-identity
goreemark editor-revision-restore-plaintext /absolute/new.gmdrev.age /absolute/identity EXPECTED_SNAPSHOT_SHA256 /absolute/restored.gmd
```

Snapshot creation takes one to eight explicit independently trusted classic age recipients, validates the original revision and draft including header and newline fidelity, encrypts before staging, rechecks the original revision immediately before exclusive publication and verifies the new ciphertext file. No plaintext revision staging file is written. A recovery draft, package or other payload cannot be admitted as a revision. Decryption uses the existing bounded full-envelope authentication and explicit private identity file permission check, then canonical record and source admission. No automatic fallback or key discovery. The inspect operation emits metadata only. Diff requires separate explicitly selected identities for both records and emits sensitive literal source rows within the existing 512-line/128 KiB limits, otherwise summary only. The deliberately named restore-plaintext command creates an unencrypted .gmd file in a trusted private directory with exact bytes and no overwrite, only after matching the inspected revision digest. It does not mutate the original or encrypted records.

Encryption provides recipient confidentiality and payload integrity, not authenticated authorship or ancestry. Selected buffers are zeroized; JSON, parser, operating system and process copies are not guaranteed erased. Do not log decrypted output or use shared destinations for plaintext export. Existing trusted-path, fsync, final-revision race and uncertain-publication limits apply. Graphical encrypted history, encrypted document export, automatic history catalogs, key lifecycle and power-loss qualification remain open.

Independent standard age interoperability checks exercise two recipients, separate identities, exact CRLF restoration, bounded diff, wrong/permissive identities, malformed/truncated/appended ciphertext, noncanonical decrypted record, recovery/package confusion denial, invalid/stale draft and duplicate recipient rejection, no plaintext staging and no overwrite. All 117 existing Rust tests and 18 independent suites passed. Unchanged native history and form binaries also passed regression against the new engine. No new dependency or cryptographic algorithm; no graphical encrypted revision support claimed.

## dev.24: native confidential revision management

The editor offers an explicit Encrypted revision action for a valid draft: select a fresh local .gmdrev.age file and enter independently trusted classic age public recipients. Revision history supports separate plaintext and encrypted inspection. For encrypted inspection select a private regular identity; for comparison explicitly select identities for both records again. No identity is retained in the history selection. The engine validates each record and the native panel displays bounded literal changed lines, not executable markup. Plaintext history operations cannot act on an encrypted selection. For restoration choose Export inspected encrypted revision as plaintext, select a new .gmd destination, read the explicit unencrypted export warning and confirm with the private identity. The engine revalidates the inspected digest and exclusively publishes a private plaintext copy. No implicit downgrade, overwrite, change to the current draft, or clear of dirty state.

The history panel clears selected record metadata and comparison rows on close; normal dismissal is disabled while the engine is busy. The controller discards an outstanding history result if the panel is cleared programmatically. This is ordinary UI state disposal, not protected-memory erasure. Private identity file paths are passed to the trusted child engine, not private key values. The existing trusted-path and filesystem limits, explicit export confidentiality warning and no authenticated authorship claim apply. No automatic key discovery, persistent credential preferences or encrypted document export. No production identities used.

Local Qt Quick 6.12.0 tests exercise actual snapshot, encrypted inspect, compare and export confirmation handlers, separate identities, literal diff rows, wrong identity and existing destination denial, current draft preservation and panel close clearing. Native snapshot readback via independent age and byte-identical private CRLF export verified. Native plaintext history, editor and form regressions passed. File-dialog selections supplied programmatically; manual native picker, narrow-layout and AT qualification remain open. All 117 Rust tests and 18 independent suites passed; no engine changes except version and no new dependencies. Hosted CI covers core, not Qt UI.

## dev.25: experimental guarded local replacement

The Linux CLI introduces an explicit replacement operation for a private, trusted local directory whose writers cooperate with the same directory advisory lock. Ordinary native Save copy and all prior no-overwrite operations remain unchanged. This is not a general compare-and-swap primitive, shared-storage transaction or a production save default.

```sh
goreemark editor-replace-local /absolute/private/source.gmd EXPECTED_SHA256 /absolute/private/backup.gmd < editor-lf-draft.txt
```

The caller explicitly selects the new same-directory plaintext backup and consents to replacement. Require a canonical absolute .gmd source, mode-0700 directory and singly linked mode-0600 regular source owned by the directory owner; deny symlinks, existing backup, unchanged/invalid draft, stale revision, ownership or mode mismatch and unavailable exclusive directory advisory lock. The trusted directory must be on a qualified local filesystem; the implementation does not establish filesystem type or exclude uncooperative writers. Do not use on shared, synchronized, network-mounted, externally managed or adversarial directories. Ownership/group and ordinary permission mode are checked for the new inode; preservation of ACLs, extended attributes, labels, timestamps, file identity and external references is not qualified. Do not use where such attributes matter. No encryption or automatic confidential export: the source, stage and explicit backup are plaintext.

Validate the exact original revision, immutable header, original newline convention and bounded native model; write and sync an exclusive private stage, then publish an exact-byte backup with the existing exclusive hard-link and directory-sync mechanism. Recheck original bytes, identity and selected metadata under the cooperative lock immediately before replacement. Rename the stage over the source, sync the directory, verify exact source and backup bytes, and return old/new revisions only after successful readback. The advisory lock serializes this command's cooperating writers; another writer ignoring that lock can still race the final check and rename. Trusted path components must remain stable. Never present this operation as a universal atomic revision CAS.

If any operation fails after a backup or replacement may have been published, preserve the backup and inspect actual bytes and revision state before retrying. No automatic rollback or deletion. To restore a known backup, explicitly prepare its editor representation and perform another guarded replacement against the current exact revision, with a different new backup. Test-only fault injection returns errors immediately before and after rename, verifying the original or replacement plus original backup; it is not an actual power-loss, process-kill or filesystem fault test. Full crash durability, hostile path resistance, metadata retention and cross-platform behavior remain unqualified. This milestone is CLI-only; native in-place save remains gated.

Independent synthetic tests verify directory lock contention, exactly one successful cooperating writer, stale revision, existing backup, unchanged/invalid draft, permission, symlink, hard link and cross-directory denial, exact CRLF backup, explicit restoration and stage cleanup. The new Rust test exercises both synthetic interruption points. All 118 Rust tests, 19 independent suites and unchanged native editor/form regression binaries passed against the current engine. No new dependencies. No production files used.

## dev.26: process-interruption qualification

The guarded private local replacement engine now has deterministic actual child-process termination tests. Test-only pause points stop an isolated Rust test child after candidate staging, after verified backup and final source check immediately before replacement, immediately after rename, and after directory synchronization. The parent waits for the boundary acknowledgement, terminates only that owned child and verifies SIGKILL, exact on-disk bytes, expected backup presence and release of the advisory directory lock. No pause hook is compiled into the normal release build.

| Boundary | Source after termination | Original backup | Stage residue |
| --- | --- | --- | --- |
| Candidate synced, before backup | Original | Absent | One candidate |
| Verified backup, before rename | Original | Exact original | One candidate |
| Rename, before directory sync | Replacement | Exact original | None |
| Directory synced, before final readback | Replacement | Exact original | None |

Each case also successfully performs a subsequent explicitly guarded transaction against the observed revision with a fresh backup destination, preserving any previously published backup. The disposable test fixture is removed by its owning test after verification. The production engine does not automatically discover, publish, or delete interrupted staging files. Such residue can contain plaintext candidate bytes; inspect and manage it explicitly in the trusted private directory. An uncertain operation must be reconciled against actual source and backup bytes before retry or restoration.

Local evidence: four controlled SIGKILL cases on ext4, 119 Rust tests, strict formatting and Clippy, release build, 19 independent verification suites, and unchanged native editor/form regression against the new engine. These are process-interruption tests while the operating system remains running, not simulated or actual power-loss durability, arbitrary filesystem fault injection, hostile path resistance, universal CAS, ACL/xattr preservation or shared-storage qualification. Native in-place save remains gated; the release behavior is unchanged apart from version.

## dev.27: read-only interrupted-save inspection

Inspect explicitly selected files after an uncertain guarded replacement:

```sh
goreemark editor-inspect-interrupted-save /absolute/private/source.gmd OLD_SHA256 NEW_SHA256 /absolute/private/backup.gmd [/absolute/private/.goreemark-stage-PID-COUNTER]
```

Supply distinct independently known original and candidate exact-byte SHA-256 digests. The candidate digest must describe the encoded on-disk bytes, including the original LF/CRLF convention. Do not derive the expected identities solely from uncertain files after an interruption. The inspector does not reconstruct missing transaction evidence or prove which file a process created.

Require a canonical absolute mode-0700 trusted local directory, distinct same-directory .gmd source and backup, optional explicitly selected staging filename matching the engine's numeric staging name, and an exclusive cooperative directory lock. Existing selected files must be bounded private mode-0600 singly linked regular files owned by the directory owner. Missing files are reported, not created. Unsafe paths, permission/link/size violations and busy directories are denied. No directory discovery or automatic selection. Trusted stable paths and cooperation remain required.

The response reports each file's observed original/candidate/other/missing state, byte count and digest if present, and not-selected for an omitted staging path. Pattern labels distinguish original with a selected candidate, original and original backup with a selected candidate, candidate and original backup with missing or unselected stage, and unresolved combinations. A matching digest is evidence only of byte equality, not of provenance, transaction completion, validated document content or durability. Both durability_verified and provenance_verified are always false. An unselected stage is not evidence that no residue exists. There are no writes, renames, deletion, cleanup, automatic retries or recovery recommendations. Ordinary read access may update filesystem access times. Metadata/digests can be sensitive; do not publish private inspection output.

The new independent CLI suite tests the three matching patterns, unresolved combinations, missing and unrelated bytes, private path, size, hard-link, symlink, mode and busy-directory denials, and unchanged content/mtime. The existing four real controlled child termination cases also exercise classification of their actual selected files. All 119 Rust tests, 20 independent suites and unchanged native editor/form regressions passed locally. No new dependency. Native recovery UI, explicit staging recovery/cleanup, independently retained transaction receipts, metadata retention, noncooperating writer protection and power-loss qualification remain open.

## dev.28: persistent guarded-save intent receipts

The experimental local replacement command has an explicit receipt-bearing variant:

```sh
goreemark editor-replace-local-with-receipt /absolute/private/source.gmd OLD_SHA256 /absolute/private/backup.gmd /absolute/private/intent.gmdtxn < editor-lf-draft.txt
goreemark editor-read-save-receipt /absolute/private/intent.gmdtxn
```

The existing guarded replacement preconditions remain in force. The new receipt and backup must be new distinct same-directory paths. After validation and candidate staging, but before backup publication and replacement, the engine exclusively publishes, synchronizes and reads back a private mode-0600 intent receipt. It records version, kind, source and backup basenames, exact staging basename, original and encoded candidate SHA-256 digests and a canonical record digest. No source text or absolute paths are included. Filenames and digests are sensitive metadata; keep receipts in the private trusted directory. No new dependency.

The receipt is immutable through these commands and is not a completion record, signature, proof of provenance, or durability certificate. Reading validates bounded canonical framing and record digest under the cooperative directory lock; it never follows the recorded filenames, modifies files, or assumes completion. Use the returned metadata with the explicit read-only interrupted-save inspector, independently verifying the receipt's origin and selected paths. A process may stop before receipt publication, during publication, after receipt publication but before backup, or after replacement. A receipt alone does not establish success. Retain it and any existing backup when the outcome is uncertain. No automatic recovery, cleanup, overwrite of receipts, or rollback.

Five controlled actual child SIGKILL cases verify after-stage (no receipt), after-receipt (receipt present, no backup), before rename, after rename, and after directory sync. Published receipt digests and existing backup are verified; observed document bytes and subsequent guarded transactions remain checked. These are controlled process interruption tests, not power-loss qualification. Independent CLI checks cover exact CRLF digests, receipt integrity, existing receipt and backup collision denial, wrong/invalid draft, read-only inspection, permissions, symlink and lock denial. 119 Rust tests and 21 independent suites passed. Native save-as behavior remains unchanged; existing editor/form regressions passed against the new core. Native receipt UI, explicit residue recovery, authenticated provenance, full metadata and filesystem qualification remain open.

## dev.29: explicit receipt-bound staging recovery

The Linux engine can recover a selected interrupted candidate into a new private plaintext document:

```sh
goreemark editor-recover-stage-copy RECEIPT EXPECTED_RECORD_SHA256 ORIGINAL_OR_BACKUP STAGE NEW_GMD
```

First read the explicit receipt using editor-read-save-receipt and independently establish its origin and selected paths. Supply the exact inspected record_sha256 and explicitly select the original or backup containing the expected old bytes, the recorded candidate stage and a new destination. All paths must be in the same canonical private mode-0700 directory; the cooperative directory lock remains held for the entire operation. Admit only private mode-0600 regular singly linked files owned by the directory owner. Require the canonical receipt and matching receipt digest, explicit recorded filenames, original and candidate byte digests, valid document and unchanged original profile/metadata header and newline convention. The engine verifies exact candidate bytes, rechecks all three selected inputs immediately before exclusive publication and uses the existing bounded synced stage/readback mechanism. No automatic path discovery.

The new .gmd destination must be distinct from the recorded original and backup even if either is missing. No existing destination is overwritten. The original, backup, receipt and interrupted stage are not modified or deleted. This is explicit plaintext recovery, not a transaction replay, authenticated provenance, completion claim, rollback or cleanup operation. A stale or untrusted receipt must not be used as authority. A self-consistent record cannot bypass document admission. Existing trusted-path and cooperating-writer preconditions, noncooperating path race, filesystem durability and metadata limitations apply. An interruption before receipt publication cannot be recovered through this receipt-bound operation. Uncertain output requires inspection before retry. Stage residue is retained for explicit user management.

Local tests: all five actual child SIGKILL cases retain the earlier assertions; both after-receipt and pre-rename cases also recover the exact candidate to a separate copy with source and stage unchanged. Independent CLI cases verify CRLF exact bytes using the original backup, receipt/stage/basis digest and filename denial, invalid document rejection even with consistent record digests, permission/link/lock denial, missing original destination denial, existing destination and cooperating race protection. 119 Rust tests, 22 independent suites and unchanged native editor/form regression passed. No new dependencies. Native receipt/recovery interface, residue deletion, power-loss qualification and native guarded save remain outstanding.

## dev.30: native interrupted-save recovery

The native editor's Interrupted save recovery action opens a separate panel. Select an explicit local .gmdtxn receipt. The engine validates its canonical record and private file constraints; the panel shows the recorded source, backup and stage basenames and the old, candidate and receipt SHA-256 digests. Independently verify the receipt origin and filenames. Only after the user chooses Inspect these listed files does the controller submit the displayed same-directory filenames to the existing read-only inspector. No automatic discovery or file access from receipt selection alone. Observed source, backup and stage byte states are displayed; these do not establish provenance, completion or durability.

The panel enables recovery from the original or backup only when the observed basis matches the old revision and stage matches the candidate. Select a new local .gmd file, then explicitly confirm plaintext recovery. The engine rechecks the inspected receipt digest, selected filenames, exact original and candidate bytes, document admission and all private-directory constraints, and exclusively publishes a new document. The current draft, original, backup, stage and receipt remain unchanged. No replay, deletion, overwrite, implicit adoption of recovered content or transaction completion claim. After successful recovery the observed state is cleared and must be inspected again before another copy. Failed operations clear the selection and warn to reinspect any requested destination before retrying. Closing clears the panel; ordinary dismissal is disabled during active operations. This is UI state disposal, not protected memory.

Native Qt 6.12.0 tests cover receipt metadata, explicit inspection, recovery from original backup, actual cancel/confirm handlers, existing destination denial, malformed and nonlocal receipt denial, missing stage disables recovery, close-state clearing, exact CRLF recovery and unchanged existing files and dirty draft. File selection supplied programmatically; native original-basis button is implemented, while original-basis recovery is verified in core tests rather than separately exercised in the GUI. Initial fixture noncanonical path was correctly rejected; fixture canonicalization corrected, safeguards unchanged. Fixed lingering working status and verified final status. 119 Rust tests, 22 independent suites, native editor/form and transaction regression suites (11 Qt passes including setup/cleanup) passed locally. No core behavior changes beyond version. No new dependencies. Native guarded save, manual chooser, accessibility, power-loss and wider storage qualification remain outstanding.

## dev.31: experimental native guarded replacement

The native editor offers a separate Experimental replace original action for a validated dirty draft. Ordinary Save copy remains the default. The confirmation identifies the original path, requires new same-directory backup and intent receipt destinations, and requires explicit acknowledgement of private local replacement and plaintext backup. The existing Linux engine enforces canonical private mode-0700 directory, single-link mode-0600 source, ownership/mode checks, cooperative directory lock, exact original revision, validated candidate, exclusive receipt and backup publication, final source recheck, rename, directory sync and readback. Do not use in shared, synced, network-mounted, adversarial or externally managed directories, or where preservation of file identity or extended metadata matters.

The controller computes the expected candidate digest from the exact LF draft encoded with the original newline convention. Only a successful bounded versioned response with matching old and new digests, verified backup and published receipt rebinds the editor session to the new revision and marks the unchanged draft saved. Subsequent edits validate against the new revision. Automatic encrypted checkpointing is stopped before replacement because its revision binding would change; earlier recovery copies remain intact. No automatic retry, rollback or receipt deletion.

Any unconfirmed replacement (including an engine error, timeout, malformed or unexpected response) permanently fences ordinary saving and replacement for that editor session. The old binding and draft are retained, dirty remains true, automatic checkpoints stop, and validation against the potentially stale source is suppressed. Manual recovery checkpoints remain available against the last known revision, and explicit receipt inspection/recovery remains available. Reconcile actual source, backup and receipt bytes before reopening. An error does not establish that the original is unchanged. An intent receipt alone does not establish transaction completion or durability.

Local verification: reproducible tools/check_native_guarded_save.sh ENGINE QT_EDITOR_TEST_BINARY creates disposable private fixtures and runs three native test scenarios (LF, CRLF, and deliberately lost success response after an actual synthetic replacement), with exact independent source/backup/receipt readback. Tests cover consent, cancellation, two consecutive replacements, revision rebinding, collision denial, persistent failure fence, disabled retry and manual recovery checkpoint after lost response. The core's 119 Rust tests, five controlled child interruption cases and 22 independent verification suites passed; native editor/form/transaction recovery regressions also passed. All tests use synthetic data. Native file selections were supplied programmatically, not manually through OS choosers. No new dependencies. This remains experimental; no universal CAS, noncooperating writer protection, complete metadata preservation, actual power-loss durability, broad filesystem qualification, Android, independent review or Candidate acceptance is claimed.

## dev.32: verified Save copy session rebinding

Save copy explicitly continues editing the newly saved document, leaving the original unchanged. Previously the saved draft was marked clean but the source path and revision remained bound to the original. A subsequent guarded replacement could therefore target an unintended document. The editor displays the current editing path and explains the copy behavior. The CLI editor-save-as success response now includes previous_revision and revision (exact encoded bytes) in addition to version and saved. Existing clients ignoring additional fields remain compatible; the new editor requires the revision fields and fails closed with older engines.

Only a successful bounded response with the expected original and independently computed LF/CRLF candidate digest rebinds the path and revision and marks the draft clean. Failure, destination collision or lost response retains the original binding and dirty draft; inspect any requested destination before retrying. Pending copy path is discarded on completion or failed process startup. Automatic encrypted checkpointing stops before copy because its revision binding may change; earlier copies are retained. No automatic deletion or replacement of either document. Existing trusted-path and storage limits remain.

The reproducible local tools/check_native_copy_binding.sh ENGINE QT_EDITOR_TEST_BINARY runs four disposable native scenarios: LF and CRLF copy followed by guarded replacement of the copy, existing destination collision, and an actual exclusive copy with a deliberately lost success response. Independent source, copy, backup and receipt readback establishes exact bytes, correct receipt source basename and original preservation. All four pass. Core 119 Rust tests, strict fmt/Clippy, release build and 22 independent suites passed, including strengthened CLI save-as digest checks. Native editor, form, transaction recovery and three guarded-save scenarios also passed (32 Qt passes total including setup/cleanup). File picker input was supplied programmatically; no actual power-loss, noncooperating writer, full filesystem metadata, accessibility, Android, hosted Qt or Candidate qualification claimed.

## dev.33: persistent private revision catalogs

The Linux engine supports immutable explicitly selected plaintext revision catalogs:

```sh
goreemark editor-catalog-create NEW_GMDCAT ABSOLUTE_GMDREV...
goreemark editor-catalog-inspect ABSOLUTE_GMDCAT
goreemark editor-catalog-verify ABSOLUTE_GMDCAT EXPECTED_CATALOG_SHA256
```

A new .gmdcat holds 1–32 selected same-directory .gmdrev records, sorted by filename, with exact record file SHA-256, recorded parent and revision digests, source byte and line counts, newline convention and canonical catalog digest. The manifest is bounded to 32 KiB; it contains no source text or absolute paths. Filenames and digests remain sensitive. Require canonical absolute private mode-0700 directory, cooperative directory lock, mode-0600 singly linked regular files owned by directory owner, and canonical validated revision records. Creation rechecks exact selected file digests before exclusive synced publication. Existing catalogs are never overwritten.

Inspection validates canonical metadata and catalog digest without opening referenced records. Explicit verification against the inspected catalog digest opens and admits every listed record, compares exact recorded metadata and record file digest, and rechecks the catalog. It reports an observed matching set, not authenticated authorship, ancestry, stable document identity, complete history, temporal ordering or a durable snapshot of external writers. Trusted stable paths and cooperating writers remain required. No directory scanning, automatic history discovery, automatic mutation or deletion. Repeated content under different filenames is allowed; duplicate filenames are denied. Create a new catalog to change the selected set. No encrypted catalogs or encrypted-record entries yet; encrypted history remains supported through existing separate commands.

Independent checks cover deterministic ordering, exact record digests, metadata-only inspection with missing record, changed/missing record rejection, actual 32 distinct entries and 33-entry denial, malformed record and catalog, path/mode/link/lock denial, no-overwrite and competing publication, input preservation. All 119 Rust tests, strict fmt/Clippy, release build, 23 independent suites and 21 native Qt regression passes (including setup/cleanup across four copy-binding and three guarded-save scenarios) passed locally. Existing five controlled process interruption cases remain in the Rust suite. No new dependencies. Native catalog UI, encrypted catalog, authenticated ancestry, power-loss and broad storage qualification remain open.

## dev.34: native revision catalog management

The native editor offers a dedicated Revision catalogs panel. Create catalog opens a separate confirmation with an explicit selection of 1–32 plaintext revision files and a new same-directory .gmdcat destination. The controller checks local distinct paths and the engine enforces the existing bounded canonical, private-directory, lock, exact digest and exclusive publication rules. The dialog lists the selected paths before creation and clears its selections on close. No automatic discovery or encrypted-record admission.

Inspect catalog reads metadata only. The panel displays the catalog digest, selected filenames, recorded parent and revision digests, record file digests, byte and line counts and newline convention as literal text. Verify all listed records is a separate explicit operation against the inspected catalog digest. Successful verification indicates that listed records matched at verification time, not authenticated ancestry, complete history or permanent verification. Failure clears stale metadata and verification state and warns to reinspect any requested output before retry. Closing clears the panel; normal dismissal is disabled during active operations. No automatic opening, restoration, deletion or overwriting of listed records or changes to the current draft. This is ordinary state disposal, not protected-memory erasure. Existing filesystem and trusted-path constraints remain.

Local reproducible tools/check_native_catalog.sh ENGINE QT_EDITOR_TEST_BINARY verifies create dialog cancellation and confirmation, actual rendered rows, explicit verification, inspection of a catalog with missing record followed by verification denial, malformed catalog and duplicate/collision denial, close-state clearing, exact independent catalog readback and unchanged current dirty draft, source and revision records. The initial strict compiler indentation warning and dialog property reset error were corrected and retested without weakening checks. 119 Rust tests, strict fmt/Clippy, release build, 23 independent verification suites, native catalog, copy binding, guarded save, transaction recovery and form suites (32 Qt passes including setup/cleanup) passed locally. Core unchanged apart from version. File selections supplied programmatically; manual chooser, narrow layout, accessibility, encrypted catalog, stable identity, authenticated history, Android and storage qualification remain outstanding. No new dependencies.

## dev.35: confidential revision catalogs

The Linux CLI supports explicit encrypted revision catalogs:

```sh
goreemark editor-catalog-create-encrypted NEW_GMDCAT_AGE RECORD_IDENTITY CATALOG_RECIPIENT GMDREV_AGE...
goreemark editor-catalog-inspect-encrypted GMDCAT_AGE CATALOG_IDENTITY
goreemark editor-catalog-verify-encrypted GMDCAT_AGE EXPECTED_CATALOG_SHA256 CATALOG_IDENTITY RECORD_IDENTITY
```

Choose 1–32 encrypted .gmdrev.age records in the same canonical private mode-0700 directory. This version uses one explicitly selected private identity capable of decrypting every listed record, and one explicit public age X25519 recipient for the catalog. Catalog and record identities may differ. The existing standard age envelope and canonical revision admission are reused. No new cryptographic protocol or dependency. The canonical manifest has a distinct encrypted-catalog kind, record ciphertext SHA-256 pins and the existing revision metadata; it contains no document text or absolute paths. Its plaintext limit is 32 KiB and ciphertext limit is plaintext limit plus 64 KiB. The engine validates each encrypted record, checks exact selected ciphertext digests before publication, and exclusively publishes and reads back only ciphertext. Creation returns a status only, not the manifest. Existing private file, cooperative lock, stable-path and no-overwrite constraints apply.

Inspection explicitly decrypts catalog metadata to stdout, without opening listed revisions. Protect that output; it includes sensitive filenames and revision digests. Verification separately decrypts the catalog, checks the expected manifest digest, and validates all listed encrypted records against exact ciphertext pins and metadata using the explicit record identity. No plaintext-record fallback, automatic discovery, plaintext file export, deletion, or authenticated ancestry claim. Serialized sensitive buffers use the existing zeroizing mechanisms where applicable; JSON objects, stdout, OS memory and external logging are not guaranteed erased. Encryption does not authenticate the sender. Noncooperating writer, key custody, filesystem and power-loss qualifications remain open.

Independent age interoperability in both directions, separate identities, wrong/permissive identity denial, missing or changed records, ciphertext truncation/append/corruption, canonical framing and type confusion, duplicate/collision/path/link/lock denials and no plaintext publication passed with synthetic fixtures. Local 119 Rust tests, strict fmt/Clippy, release build, 24 independent suites, and eight existing native plaintext catalog/copy/guarded-save scenarios (24 Qt passes including setup/cleanup) passed. Native confidential catalog UI, multiple catalog recipients, per-record identity selection and authenticated history remain future work.

## dev.36: native confidential revision catalogs

The Revision catalogs panel now handles both catalog types. Plaintext and encrypted catalogs have separate actions, file filters and verification buttons, and one type is never accepted in place of the other.

**Create encrypted catalog** requires 1–32 encrypted .gmdrev.age records, a new .gmdcat.age destination in the same private directory, one private identity that opens every selected record, and exactly one public age recipient for the catalog. The create button stays disabled until all four are supplied. Only ciphertext is written, and existing files are not overwritten. The engine returns a status without the manifest, so the panel does not display catalog contents after creation; inspect the new catalog with its identity to confirm that you can open it.

**Inspect encrypted catalog** requires the catalog identity and displays decrypted filenames, digests and sizes as literal text. Listed records are not opened. **Verify all encrypted records** separately requires the catalog identity and the record identity, and checks every listed record against its ciphertext pin and metadata. Records are decrypted in engine memory for checking and are not displayed or saved.

Identity selections are cleared whenever a dialog closes and must be chosen again for each operation. Identity paths are passed to the engine as process arguments, so other processes of the same user, and other local users where process listings are not restricted, can see the path during an operation; identity contents are never passed that way. Any failed, timed-out or mismatched reply clears displayed metadata and the verified state. The controller also rejects a well-formed reply of the wrong catalog type. Closing the panel clears it. This is ordinary state disposal, not protected-memory erasure. Encryption does not authenticate the sender, and neither catalog type authenticates ancestry or complete history.

Run the native check with:

```sh
bash tools/check_native_encrypted_catalog.sh ENGINE QT_EDITOR_TEST_BINARY AGE_KEYGEN
```

The narrow-window check exposed an existing layout binding loop in the unsaved-changes prompt. The prompt now has a bounded height, and the check confirms that it opens with its discard action inside a 360-pixel window and keeps the draft when dismissed.

It covers create cancellation and confirmation, input clearing, rendered rows, separate inspection and verification, swapped identities, a group-readable identity, malformed and wrong-type replies, an engine that can no longer start, a missing record, mixed record types, duplicates, invalid or multiple recipients, an existing destination, wrapping of the catalog actions in a 360-pixel window, and preservation of the draft, source and records. File selections are supplied programmatically. Manual file choosers, assistive technology, multiple catalog recipients, per-record identities, authenticated history, Android and storage or power-loss qualification remain outstanding.

The older native editor suites had no runnable script. This command builds their disposable fixtures and runs manual editing with LF and CRLF sources, plaintext and encrypted history, interrupted-save recovery, and automatic encrypted recovery including its real 10-second timer. It then reads the outputs back through the CLI and checks that sources and existing records are unchanged:

```sh
python3 tools/check_native_editor.py ENGINE QT_EDITOR_TEST_BINARY AGE_KEYGEN
```

## dev.37: document identity in revision history

```sh
goreemark document-id FILE
goreemark document-id-assign FILE
goreemark document-id-renew FILE
goreemark document-id-remove FILE
```

The last three print a complete candidate document to standard output and never write a file. `assign` refuses a document that already has an identity. Use `renew` when a copy becomes a separate document, and `remove` before sharing a copy that should not be linkable. Removing an assigned identity restores the original bytes exactly; the one exception is a file holding only the marker with no line ending, which keeps the added line ending.

Revision inspection reports `document_id`, and comparison reports `same_document`: true or false when both records have an identity, and null when either does not. The native history panel shows both, for plaintext and encrypted records. The values are read from the recorded source, so the revision and catalog formats are unchanged and existing records stay valid. Catalogs do not yet store or compare identities. Since dev.39 the native editor can save a copy with an identity added, replaced or removed.

tools/check_identity.py checks random UUID form, exact removal, preserved rendering, edit protection, and continuity through revisions, restoration and packages.

## dev.39: document identity and signed history in the editor

**Document ID…** shows the current ID and saves a new copy with an ID added, replaced or removed. The copy is made from the saved document, so the action is unavailable while there are unsaved changes. The original is never changed, existing files are never overwritten, and the editor stays on the open document. The panel states that an ID lets copies be linked and does not prove who wrote a document. It resets to the replace option each time it opens. Removing an ID does not remove the author, title or other metadata.

```sh
goreemark editor-identity-copy ABSOLUTE_FILE EXPECTED_SHA256 NEW_ABSOLUTE_GMD assign|renew|remove
```

**Verify signed history…** in the history panel takes 1 to 32 revisions, oldest first, each with its signature and a public key the user trusts. The key stays selected for the next revision; everything is cleared when the panel closes. Changing the list withdraws an earlier result. The editor rechecks the record count, order, links, document identity and signer format in the engine's reply, and a failed or mismatched reply shows nothing as verified. The limits in docs/AUTHENTICATION.md apply: signing time and omitted or newer revisions are not checked.

tools/check_native_editor.py covers both with LF and CRLF sources, an existing destination, unsaved changes, wrong order, a gap, a wrong key, repeated records and an engine reply that covers too few records. File selections are supplied programmatically; real file choosers and assistive technology remain untested.

## New documents (dev.43)

The start screen of the editor has a New document button (or Ctrl+N). The document starts with the profile line and the title “Untitled”, which is selected so that typing replaces it. It exists only in the window: no file is made before the first save, and closing an untouched new document asks nothing. After a change, closing asks first, like any other draft.

Save asks where the document goes. It never replaces a file. When the name is taken, the editor says so and keeps the draft ready for another name. After the first save the document behaves like any opened one: later edits are checked against the saved file, and Save copy makes another new file.

Until the first save, document IDs, revision snapshots and replacing the original are off, because they need an original file. Recovery copies work, also encrypted and automatic ones. A recovery copy of an unsaved new document can be restored in any other new document.

```sh
goreemark editor-new
goreemark editor-new-preview < draft.gmd
goreemark editor-new-save /absolute/new.gmd < draft.gmd
```

- `editor-new`: the starting text and its SHA-256 revision, in the same form as `editor-open`. Reads and writes no file.
- `editor-new-preview`: checks a draft against the starting text, with the rules of `editor-preview`. The profile line cannot change and a metadata header cannot be added.
- `editor-new-save`: the exclusive, synced and re-read publication of `editor-save-as`, with the same file rights (0600) and limits. `previous_revision` in the reply is the revision of the starting text.

Tests: `tools/check_editor.py` for the commands, including refused drafts, taken names, links and two saves at once; `tools/check_native_start.py` for the button, keyboard, closing question, refused names and later edits. A real desktop, file chooser and screen reader are not tested.

## Screen (dev.44)

One toolbar holds the document name, Undo, Redo, the view, Save and More. The text gets the rest of the window, and one line at the bottom says what the editor is doing. A problem is written as “Problem:” there, so nothing depends on color.

| Keys | What they do |
| --- | --- |
| Ctrl+S | Save. A new document asks for a name first (dev.46) |
| Ctrl+Shift+S | Save a copy, where the desktop uses these keys (dev.46) |
| Ctrl+Z, Ctrl+Shift+Z | Undo, redo |
| Ctrl+1, Ctrl+2, Ctrl+3 | Write, Both, Read |
| F10 | More: save a copy, saved versions, recovery and document details |
| Esc | Close the panel, or go back one page (dev.45) |

A window narrower than 720 pixels shows either the text or the preview, and Undo and Redo move into the menu.

**Typing is never held by checking.** Before dev.44 the text was read-only during each check, so a letter typed at that moment was lost. Now a newer draft is checked again afterwards. Saving, recovery and other file work still hold the text until they finish.

**The preview keeps the last valid text** while a newer one is checked, and says “Preview, updating…”. The controller itself still drops the model at once, and Save stays off until the exact text is valid. A refused text has no preview.

The colors come from the GoreeMark icon and follow a dark desktop, also in every panel and question. The preview keeps the colors that other programs use for documents.

Tests: `native/tests/tst_editor_screen.qml`, run by `tools/check_native_start.py`. They measure the room for the text at four window sizes, that every button fits, that each command is in the menu and reachable by keyboard, typing during a slow check, the preview, and contrast in light and dark (7:1 for text, 4.5:1 for smaller labels). Not covered: a real desktop, a screen reader, very large text and high-contrast themes.

## Panels (dev.45)

More opens one panel at a time beside the text, so the text stays in view and can be edited. In a window narrower than 720 pixels the panel takes the place of the text. Older sections of this page use the earlier names; this table says where each command is now.

| In More | What is there | Earlier name |
| --- | --- | --- |
| Saved versions | Save, open, compare and bring back a version; check who signed; lists | Revision history, catalogs, signed history |
| Recovery | Copies while you write, a copy now, bring back a copy, “Was a save cut short?” | Automatic, plain and encrypted recovery, interrupted save |
| Document details | Name, folder, line endings and ID; a copy with a new ID or without one | Document ID |
| Save a copy | A new file; the editor goes on in it (dev.46) | Save copy |

The words changed, the rules did not. Every action has the same checks and limits as before, a result is called checked only after the engine confirmed it, and key files are chosen again for each action. Digests and exact file states are under “Technical details”.

**Lists.** `editor-catalog-states` and `editor-catalog-states-encrypted` take the same arguments as `editor-catalog-verify` and `editor-catalog-verify-encrypted`. They report each version as `same`, `changed`, `missing` or `unreadable`, and `records_verified` is true only when all are `same`. A wrong list, digest or list key is still an error without a result. A list proves that files are unchanged since it was made. It does not prove who made them.

Tests: `native/tests/tst_editor_screen.qml` opens each panel at five window sizes and colors with real versions, signatures, a changed list and a save that was cut short. It checks that every button and text fits, contrast, Escape, and that closing a panel forgets keys and results. The flows with keys run in `tools/check_native_editor.py`. Not covered: a real desktop, a screen reader, very large text and high-contrast themes.

## Save (dev.46)

Save puts the text in the same file. Nobody chooses a backup or a safety note. It replaces “Save over the original”; “Was a save cut short?” stays for safety notes made before dev.46, and the engine keeps `editor-replace-local` and its companions.

### What the person sees

| Moment | What happens |
| --- | --- |
| Save | The state beside the name says “Saved at” and the time. The icon's page writes itself again, once |
| Save right after typing | The save waits for the check of the newest letters |
| Another program changed the file | Nothing is written. The choices are a copy, putting this text in the file, looking at the difference, or not now |
| The save can't be done | A notice says why, that the file still has its old text, and offers another try or another place |
| The file can't be replaced safely | “Can't be changed here”, and Save becomes “Save a copy” |
| A save was stopped | On opening, both complete texts are offered. The one that is not used is kept |
| Closing with changes | Save and close, don't save, or keep writing. The window closes only after the save has worked |

### How a save works

1. The draft is checked against the text that was opened. The file must still hold the text that is to be replaced.
2. A record of the save is written to the document's private folder. Then the new text is written beside the document as `.goreemark-save-…`, with the file's own rights, group and extended attributes, synced and read back.
3. The old text is added to the earlier texts.
4. Both files change places in one step (`renameat2` with `RENAME_EXCHANGE`). The document always has one whole text.
5. The file that came out is compared with the one that was expected: the same file, bytes and rights. If another program was faster, the two change places again and the person is asked. If yet another text appears during that, it is kept with the earlier texts.
6. The folder is synced, the document is read back, and the leftovers go.

A lost answer is never called saved. Trying again is safe, because the engine recognizes the text that is already in the file.

### Earlier texts

They are in `~/.local/share/goreemark/earlier`, or under `XDG_DATA_HOME`: one folder (0700) for each document path, with files (0600) named by number, time and SHA-256. A damaged file is not offered. **They are not encrypted, and deleting or moving the document does not delete them.** “Technical details” shows the folder, and “Delete these” empties it. The setting is per computer. A text of another program, and the unused text of a stopped save, are kept even when it is off.

### Commands

```text
goreemark editor-begin DOCUMENT STORE
goreemark editor-check BASE_SHA256 LF|CRLF BASE_BYTES < base-then-draft
goreemark editor-save DOCUMENT BASE_SHA256 LF|CRLF BASE_BYTES REPLACED_SHA256 keep|forget STORE < base-then-draft
goreemark editor-save-copy BASE_SHA256 LF|CRLF BASE_BYTES NEW_DOCUMENT < base-then-draft
goreemark editor-finish-save DOCUMENT STORE newer|file CURRENT_SHA256 NEWER_SHA256
goreemark editor-compare-file DOCUMENT < draft
goreemark editor-earlier-list DOCUMENT STORE < draft
goreemark editor-earlier-open DOCUMENT STORE ID < draft
goreemark editor-earlier-copy DOCUMENT STORE ID NEW_DOCUMENT
goreemark editor-earlier-clear DOCUMENT STORE
```

Paths are absolute. `BASE_BYTES` is the length of the opened text with LF endings; the draft follows it. `editor-save` answers `saved`, `changed` with the digest that is in the file now, or `failed` with one of: full, denied, read-only, missing, link, names, owner, special, rights, unsupported, store, busy, failed. A refused request ends with an error and no answer.

### Limits

- The file must be a regular file with one name that belongs to the person. Links, extra hard links, other owners, special mode bits and write-protected files are offered as a copy.
- The disk must support the exchange step. The common Linux file systems do; some network and FAT disks don't, and there Save offers another place.
- A program that already has the file open and writes into it in the same instant as step 5 can still write into the replaced file. Programs that save by replacing the file are covered.
- Security labels are set by the system for the new file. Creation time and other names of the old file are not carried over.

### Tests

- `src/file_save_tests.rs`: rights, attributes, line endings, ten earlier texts, other programs also in the last instant, full disk at each write, two windows at once, foreign and damaged records, and a hard stop at eight points of a save.
- `tools/check_save.py`: the same through the command line, 80 real kills at random moments, and a really full small disk where the computer allows one.
- `tools/check_native_save.py`: each row of the table above in the real editor window, with every file read back separately.
- `native/tests/tst_editor_screen.qml`: the screens in light, dark, narrow and very small windows.

Not covered: a real power cut, network disks, a real desktop, Wayland, a screen reader, very large text and high-contrast themes.

## The page of a new document (dev.47)

A new, empty document shows a small page in the preview, with the words “Your page appears here as you write.” The signs that GoreeMark is written with come over from the writing side, and each becomes a part of it: `#` the headline, `|||` the bars and `[ ]` the tick. At the end it is the page of the icon.

- It takes 2.8 seconds and plays once for each new document. Then the page rests.
- Nothing waits for it. The title is selected from the start, and the first letter makes the page go away, also while it moves. Undo back to the untouched document shows it again, at rest.
- When the desktop asks for less movement, only the resting page is shown. When it is not seen, it stops.
- In a narrow window it appears in Read, because Write has no page. It shrinks in a small window; without room for it, only the words are shown.
- It takes no clicks and no focus. A screen reader gets the words, not the picture.

The movement was drawn first and approved on December 27, 2026. It is made only for GoreeMark and is part of the program: `native/qml/NewPage.qml`, `new-page.svg` and `new-page-dark.svg`. No new dependency.

Tests: `native/tests/tst_editor_screen.qml` checks it in light, dark, narrow and very small windows, with ten fixed moments for comparison with the drawing. Not covered: a person using it on a real desktop, a screen reader and very large text.

## On a GNOME desktop (dev.49)

- **Names of new files:** the ending may be left out. `SaveDialog.qml` adds it, because GNOME gives back the name as it was typed. An existing file is still refused, never replaced.
- **Dark or light:** `desktop.cpp` asks the desktop portal once at the start, for a quarter of a second at most, and follows later changes. Without an answer, Qt's own answer counts.
- **Cursor:** the text is locked for a moment during a save. The cursor and a selection are put back afterwards, because Qt moves them to the end.
- **Larger text:** followed since dev.51, see below.

Tests: `goreemark-desktop-tests` with a made-up portal on a private session bus, `tst_editor_screen.qml` for file names, `tst_save.qml` and `tst_start.qml` for the cursor. The editor was also tried in a private, invisible GNOME 46 Wayland session with typed keys: a new document, its first and second save, closing, opening, and dark colors.

## Larger text (dev.51)

The editor and the viewer use the text size that the desktop asks for, from the usual size up to twice as large, and follow a change while they are open. Text, buttons, signs and menus grow together.

- **Where the size comes from:** the setting for larger text in GNOME and its relatives, asked from the desktop portal together with dark or light. Under X11, desktops pass the setting on as the resolution of the screen and Qt draws everything larger by itself, so nothing is added there. KDE has no such setting; a font larger than its usual one counts instead, from the next start on.
- **What is refused:** an answer that is not a number, is zero, below zero or beyond 10. A size below the usual one is not followed, and one above 2 counts as 2.
- **Headings** grow by the same step as the text, not by the same share, so that long words still fit.
- **Small windows:** the document always has the full size. Bars, buttons and panels grow less when the window has no room for them: in the smallest window, 320 by 420 pixels, one and a half times.
- **Room:** text and preview stand beside each other in windows that are wide enough for the larger text. Names and buttons take two lines, labels stand above their values, and long words on buttons go on in the next line. In a low window the title of a question moves with its words, so that the answers stay in sight. The small page of a new document leaves out its words where they have no room.

Each screen gets the size through `textSize`. `zoom` is what the bars and buttons use, `px()` gives the size of a text and `tall()` the height of a button.

Tests: `goreemark-desktop-tests` with good, missing and hostile answers and with changes. `tst_editor_screen.qml` and `tst_start.qml` open every panel, question, menu and page at one and a quarter and at twice the size, from 320 by 420 to 1500 by 900 pixels, and check that no text is cut off and every button fits. The editor was also tried in a private, invisible GNOME 46 Wayland session: at 125% from the start, then 200% and back to the usual size while it was open. Not covered: a person using it on a real desktop, a screen reader and high-contrast themes.
