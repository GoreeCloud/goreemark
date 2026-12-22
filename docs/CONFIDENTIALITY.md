# Confidential GMDX — experimental dev.10

A confidential package is an unchanged canonical GMDX archive encrypted as a standard binary age v1 file, conventionally named DOCUMENT.gmdx.age. See https://c2sp.org/age. Use established age encryption, not a proprietary envelope. This initial compatibility profile accepts classic X25519 age1 recipient strings and AGE-SECRET-KEY- identities. Classic X25519 is not post-quantum; upstream age 0.13 recommends its hybrid post-quantum identity for new keys. Post-quantum profile and migration are not yet qualified. Do not provision production identities for this experimental profile. The engine does not generate, register, store or synchronize identities. No password, plugin, SSH recipient, ASCII armor or automatic external key discovery; other native age recipient stanzas may be present but only classic identity decryption is attempted. Encryption uses fresh randomness, so ciphertext is not deterministic.

## Commands
```sh
umask 077
goreemark package-encrypt document.gmdx age1... > document.gmdx.age
goreemark package-decrypt document.gmdx.age /trusted/path/identity.txt > restored.gmdx
goreemark package-decrypt-render document.gmdx.age /trusted/path/identity.txt > restored.html
goreemark package-decrypt-get document.gmdx.age /trusted/path/identity.txt document.gmd > restored.gmd
goreemark package-decrypt-auth-render document.gmdx.age /trusted/path/identity.txt document.gmdx.sig trusted-key.pub > authenticated.html
```

Placeholders must be replaced by explicitly approved recipient public keys and identity-file paths. Encryption accepts 1–8 distinct canonical recipient strings; each can recover the entire package. Identity file accepts one classic secret line plus optional comment/blank lines (e.g. standard age-keygen output). Never put a secret key in command arguments, logs, repository, chat or ordinary documents. CLI paths must be in trusted directories; Unix checks private regular-file permissions and rejects symlinks at inspection; concurrent pathname substitution is not sandboxed. Non-Unix access control is caller responsibility. Output is stdout only; redirect to fresh files with private permissions. No automatic file extraction or overwrite.

## Validation and trust
Ciphertext at most 8 MiB + 64 KiB, header footer must occur within 16 KiB, identity file at most 4 KiB, recipients at most eight, original package limit 8 MiB. The established age library authenticates header and payload; read to EOF within bounded plaintext size before validating canonical GMDX and releasing output. Truncated, changed, appended, wrong-key, malformed, unsupported and invalid-package inputs fail closed before stdout. Decrypt returns a zeroizing plaintext buffer, and CLI identity-file bytes are zeroized; parser copies, rendered output, process memory, swap, crash dumps and host copies are not guaranteed erased. No complete hostile-input resource or memory isolation qualification.

Encryption provides confidentiality and ciphertext integrity, not sender authenticity. Anyone with recipient public keys can encrypt another package. For sender authentication sign the exact original GMDX bytes using the detached SSHSIG profile before encryption, and retain the detached signature and independently trusted signer key. Explicit package-decrypt-auth-render decrypts, validates the package and verifies the detached signature against the same plaintext bytes before rendering; no unsigned fallback. The detached signature is external and not confidential; do not publish it or any associated metadata for sensitive content. Other decrypt commands do not authenticate sender.

## Recovery and lifecycle
Use an independently approved recovery recipient in addition to primary only when appropriate. Protect each identity separately in the authorized credential/recovery system. Verify recovery from a disposable copy with each recipient before relying on confidentiality for real documents; preserve original until validation, restore and acceptance succeed. Lost identities cannot be reconstructed from recipient keys. Re-encrypting to a changed recipient set requires decrypting with an existing identity and creates a new ciphertext; old ciphertext remains readable to its original recipients. Revocation, rotation, production vault/Cipher integration, platform ACLs, secure deletion and backup lifecycle remain outstanding. Do not treat recovery testing with synthetic keys as a real backup or production enrollment.

## Qualification
Pinned age 0.13.0 MIT OR Apache-2.0 (legacy compatibility feature, default features disabled) and zeroize 1.9.2; established library cryptography. OSV query of all 194 exact locked registry versions found one informational unmaintained advisory RUSTSEC-2026-0374 for basic-toml 0.1.10, through i18n-config and proc-macro localization dependencies, not a reported exploitable vulnerability. No patched basic-toml version in advisory; upstream dependency replacement and independent security review remain release gates. No production secrets or data were used; independent age CLI 1.1.1 fixture package obtained from signed Ubuntu package index and checksum checked, extracted without installation. No new release artifact or production deployment.

## Native viewer fidelity and encrypted opening (dev.13)
Typed inline runs support bold, italic, strike-through and inline code, with escaped fixed native markup. Explicit encrypted and signed-encrypted native opening reuse bounded age and SSHSIG admission; no plaintext file created by the viewer, no unsigned fallback in authenticated mode. See docs/VIEWER.md. Full editor, broader fidelity, platform key lifecycle, MIPS and release qualification remain open.

## dev.17 confidential recovery and newline preservation
Explicit age-encrypted recovery CLI, ciphertext-only publication and exact recovery validation; uniform LF/CRLF native source editing with original-byte revision and original newline convention preserved. See EDITOR.md. No graphical encrypted recovery, automatic journal, in-place saving or Candidate adoption.
