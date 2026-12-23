# File discovery and ecosystem adoption — proposed contract

GoreeMark is intended to become the first-class default internal document format after formal Candidate acceptance. Existing Markdown, PDF and other formats remain accessible. This proposal is not Candidate acceptance, production registration, or authorization to migrate authoritative documents.

| Suffix | Proposed local MIME type | Admission |
| --- | --- | --- |
| .gmd | application/vnd.goreecloud.goreemark | Parse UTF-8 and profile; source is unauthenticated |
| .gmdx | application/vnd.goreecloud.goreemark.package | Canonical GMDX validation; explicit authentication policy |
| .gmdx.age | application/vnd.goreecloud.goreemark.encrypted | Bounded age decryption; identity required; signer trust separate |
| .gmdx.sig | application/vnd.goreecloud.goreemark.signature | Detached signature, never document presentation |

These are proposed vendor media-type identifiers, not IANA registrations. File names and declared types are hints only; never bypass byte admission, identity or signer requirements. Do not claim generic ZIP, age or signature files via magic or broad globs. Do not open .sig files as documents. Recognized malformed documents must fail closed, not silently display as another format. Do not treat missing sidecars as authentication. No remote automatic URL retrieval.

Freedesktop shared-mime-info candidate XML is under integration/freedesktop. Validate with tools/check_format_discovery.py, which creates and removes a private temporary database only. The menu entries and the icon in the same directory name no file types. Actual desktop-file handlers, file-type icons, default application selection, Android MIME dispatch and approved installation remain separate acceptance gates. Preserve existing handlers until approved. A future host must route source and package input to the shared engine, select explicit authenticated/encrypted modes, and not register a signature as viewable content.

Existing authoritative Markdown remains in force pending verified Candidate and controlled transition. Require reversible conversion, exact source preservation, fidelity and reference checks, migration inventory and application-specific readiness. Use one authoritative editable source; keep needed original and legacy access for interoperability. GitHub-required Markdown and external formats remain supported where needed. Do not migrate automatically.
