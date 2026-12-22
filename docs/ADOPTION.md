# Guarded adoption tools and byte-oriented preview SDK (dev.14)

Development implementation only. The founder's mandatory first-class format transition is conditional on verified Candidate acceptance. No live migration, source deletion, format-default installation or release is authorized by this implementation.

## Native preview SDK

`goreemark::sdk::preview(PreviewInput)` accepts an explicit borrowed byte input: source, package, authenticated package, encrypted package or encrypted authenticated package. Authenticated variants require a caller-established TrustedKey; encrypted variants require an admitted Identity. The implementation reuses existing canonical archive, signature, decryption and typed viewer-model admission. No fallback between modes. No URI resolution, automatic key discovery, filesystem or network access. The returned owned Preview has a typed Trust and document model. `into_json()` emits bounded version-1 JSON with trust label and document; no arbitrary author markup or external links are activated.

The model is a static snapshot; interactive form state still needs the existing viewer-host or a separately qualified platform session API. Identity, trust, provider authorization and lifecycle belong to the host. Decrypted copies may remain in process memory; no protected-memory qualification. No JNI, Android binary, Compose renderer or device integration is delivered here. Android must consume the same admitted model rather than reinterpret source independently.

## Reversible Markdown subset

```sh
goreemark import-markdown original.md > candidate.gmd
goreemark export-markdown candidate.gmd > restored.md
```

These commands write stdout only; use fresh destinations and never redirect to an input file. The import accepts valid unmarked CommonMark-profile source, retains every original byte after a fixed LF marker and blank line, and checks exact equality of semantic parser events and inert HTML with the new profile. Conversion fails if enabling extensions changes semantics, if a reserved component activates, or if parsing/output bounds fail. CRLF, Unicode, whitespace and reference definitions are retained in the original payload. Export accepts only an exact reconstructible compatible envelope. It does not flatten advanced GoreeMark documents or claim general Markdown/GFM, PDF, DOCX or spreadsheet conversion. Exact render comparison concerns the engine's existing inert renderer, not arbitrary third-party renderers.

## Guarded editing candidate

```sh
goreemark edit-revision original.gmd
goreemark edit-candidate original.gmd EXPECTED_SHA256 edited.gmd > validated.gmd
```

The revision is a SHA-256 of exact original bytes, not signature or authorization. The candidate must be valid GoreeMark, keep profile and metadata header unchanged, pass existing guarded body editing and reparse, match proposed bytes exactly and fit native preview limits. Stale revisions, invalid calculations and header changes fail closed before stdout. The tool does not write, lock, atomically replace, preserve filesystem ACLs, maintain undo history or implement compare-and-swap persistence; trusted paths and concurrent replacement limitations remain. The graphical editor, transactional save and recovery require separate host qualification. Package and encrypted editing are not implemented.

`preview-source FILE` and `preview-package FILE` expose static SDK snapshots to the CLI; the library additionally supports all three protected modes. Tests use synthetic fixtures and ephemeral test identities only. Existing dependencies are reused. Candidate acceptance, migration inventory and reference mapping, verified reversible persistence, broader format support, independent review, accessibility, Android and MIPS remain outstanding.
