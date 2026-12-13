# GMDX v1 — experimental portable document package

| Document control | Value |
| --- | --- |
| Status | Experimental development candidate; no stable format guarantee |
| Internal document revision | rev.4 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-13T10:25:23+00:00 |

## Container
A GMDX package is a restricted, canonical ZIP32 single-disk archive using Stored (method 0) entries only. Required files: manifest.txt first, document.gmd second, then zero to sixteen resources/NAME entries in ascending bytewise name order. No explicit directory entries. Fixed ZIP writer metadata from pinned zip 9.9.0: default DOS timestamp, Unix regular file permissions 0600, no archive comments. The exact canonical byte representation is defined by this version of the producer; the reader re-encodes verified content and rejects any differing byte. It is not a generic ZIP importer. A different ZIP producer may generate a perfectly readable ZIP that is not canonical GMDX v1. Standard ZIP readers can read the produced archive. A future interoperable profile must formalize independent canonical header bytes before stabilization.

Resources are stored as opaque bytes, never executed or implicitly rendered; explicit gmd:image references are admitted only by package-render. NAME: 1–64 ASCII bytes, starts with a lowercase letter or digit, then lowercase letters, digits, hyphen, underscore or period. Reject adjacent periods, trailing period, reserved Windows device stems (con, prn, aux, nul, com1–com9, lpt1–lpt9), uppercase, separators, control characters and Unicode names. Unique names; no nested resource paths. No links, special files, privileged permission bits, encryption, compressed entries, multi-disk ZIP, ZIP64, duplicate names, overlapping entries, prefixes, appended content or noncanonical metadata.

## Manifest
UTF-8 ASCII subset, LF only, including final LF. First line exactly `gmdx:1`. Remaining lines are `lowercase_sha256_hex decimal_byte_length entry_name` with exact single spaces, sorted by entry name. All payload entries listed exactly once, including document.gmd. Manifest does not list itself. Hashes cover exact uncompressed bytes, including source line endings. The verifier recomputes the entire canonical manifest from admitted payloads rather than trusting manifest-declared sizes. The document must validate under GoreeMark 0.1 including calculations and visuals.

SHA-256 provides integrity consistency, **not authorship or trust**. Anyone able to replace a package can also replace its manifest. No signature, encryption, authentication, media safety or access control is implied.

## Limits and verification
- Archive input: 8 MiB; total payload (excluding manifest): 4 MiB; document: 256 KiB; resource: 1 MiB; manifest: 4 KiB; maximum 16 resources.
- Check fixed ZIP32 footer, disk fields, declared count, central directory bounds and no comment before opening archive. Check exact entry count, duplicate names, offsets, overlapping ranges, names, file type, compression/encryption, mode and declared size before bounded reads.
- Verify actual sizes, CRC through ZIP reader, exact manifest and SHA-256, validate document, then compare canonical re-encoded bytes. Fail closed before exposing data. Never use archive-controlled names to create files. Library has no filesystem IO.
- No claim of a general hostile archive sandbox or complete memory/CPU qualification. Caller must manage trusted paths, process isolation and downstream handling of opaque resource bytes.

## CLI (development candidate)
```sh
goreemark pack examples/budget.gmd note.txt=examples/package-note.txt > example.gmdx
goreemark package-verify example.gmdx
goreemark package-inspect example.gmdx
goreemark package-get example.gmdx document.gmd > restored.gmd
goreemark package-get example.gmdx resources/note.txt > restored-note.txt
goreemark package-render example.gmdx > example.html
```

The CLI uses trusted local regular non-symlink input files, explicit resource names and bounded reads; concurrent pathname substitution is not sandboxed. All outputs are stdout only. No automatic extraction directory, writes, overwrite or permission restoration. Shell redirection is the caller's responsibility and can overwrite files or leave partial output if interrupted. Use new paths in a trusted directory. Package validation precedes any package data output; IO errors during output are distinct. Inspect prints manifest-derived safe names, lengths and hashes, not resource bytes. Package rendering resolves only explicit gmd:image references, through the restricted static PNG decoder/re-encoder. Missing or invalid referenced resources reject rendering before stdout. Archive verification and pack do not perform media admission; original resources remain available for exact retrieval. See SPECIFICATION.md for grammar and bounds. Unused resources are not decoded. `package-get` returns a single verified entry; the manifest itself is not a payload entry.

## Qualification
Pinned zip 9.9.0 (MIT, all default features disabled), sha2 0.10.9 (MIT OR Apache-2.0); no custom cryptography. Older zip line rejected after advisory review. Candidate compiler baseline raised from 1.85 to 1.99 (tested 1.99.1). Full signature/encryption design, resource URI policy, browser/media isolation, archive fuzzing, independent security review, cross-platform native qualification and version compatibility remain future gates. No release or Anchor claim.

## Detached GMDX authentication (dev.9)
Explicit OpenSSH SSHSIG v1 / Ed25519 / SHA-512 verification with caller-trusted public key and fixed namespace. Authenticated verify, render and retrieval use the same validated archive snapshot. Signing via independently authorized external OpenSSH signer; no private-key custody, default trust or encryption. See docs/AUTHENTICATION.md in the repository. Existing unsigned commands remain integrity-only.

## Confidential packages (dev.10)
Standard binary age v1 encryption over exact canonical GMDX bytes; classic X25519 recipient compatibility, bounded complete decryption before output, recovery recipient and explicit detached-signature-authenticated rendering. See docs/CONFIDENTIALITY.md. No new production keys, password/plugin/SSH recipient support, post-quantum qualification or integrated vault lifecycle.
