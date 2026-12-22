# GMDX detached authentication profile (experimental dev.9)

This candidate uses OpenSSH SSHSIG v1, Ed25519 and SHA-512, with the exact namespace `goreemark-gmdx-v1`. See [OpenSSH PROTOCOL.sshsig](https://github.com/openssh/openssh-portable/blob/master/PROTOCOL.sshsig) and RFC 8032. The signature is a detached ASCII-armored SSH signature, normally named DOCUMENT.gmdx.sig; it covers every byte of the canonical GMDX archive, including manifest, resources and ZIP metadata. It is not a new cryptographic protocol. The existing package format is unchanged.

## Trust and verification

The caller must obtain a raw OpenSSH Ed25519 public key independently and explicitly trust it. A comment is not a verified identity. No trust-on-first-use, remote key discovery, self-declared package trust, SSH certificates, allowed-signers list, expiry, revocation, transparency or timestamp authority is implemented. Only SSHSIG version 1, Ed25519, SHA-512, the fixed namespace and empty reserved data are admitted. The embedded signature key must equal the explicitly trusted key. Strict Ed25519 verification rejects low-order points. Public key fingerprint uses OpenSSH SHA256 notation. Limits: 1 KiB public key file, 4 KiB signature armor, existing 8 MiB archive limit. The library checks the signature before opening the archive; the verified package snapshot must also pass all existing canonical GMDX checks. Authentication does not grant permission to execute media or code.

## Sign outside the engine

Use an independently approved document-signing identity and an established OpenSSH signer. GoreeMark does not generate, import, store or read production private keys or start an agent. The signer can use an approved protected key mechanism supported by ssh-keygen. Do not reuse unrelated SSH login keys or release credentials by default. Example with an already authorized signing key (the file names are placeholders):

```sh
ssh-keygen -Y sign -f /trusted/path/document-signing-key -n goreemark-gmdx-v1 -O hashalg=sha512 document.gmdx
goreemark package-auth-verify document.gmdx document.gmdx.sig trusted-document-signing-key.pub
goreemark package-auth-render document.gmdx document.gmdx.sig trusted-document-signing-key.pub > rendered.html
goreemark package-auth-get document.gmdx document.gmdx.sig trusted-document-signing-key.pub document.gmd > restored.gmd
```

Use trusted local paths and fresh output files. Output commands validate the same in-memory archive bytes and never reopen the package after authentication. These CLI operations write stdout only. Invalid/missing signatures, invalid key, wrong key, namespace, hash or invalid package fail closed with no payload on stdout. The existing unsigned package commands still check archive integrity only; callers requiring authenticity MUST select the authenticated API/commands, not fall back to unsigned verification. File copies can be replaced concurrently outside the process; trust configuration, storage, distribution and anti-replay are host responsibilities. Detached signatures may be lost or removed; this profile does not require them for ordinary GMDX loading.

## Qualification

Pinned RustCrypto ssh-key 0.7.0 (Apache-2.0 OR MIT) with defaults disabled and std/ed25519 features; ed25519-dalek 3.0.0 (BSD-3-Clause) with defaults disabled; standard SSHSIG signed-data encoding and strict Ed25519 verification. No custom cryptographic primitives. OSV exact locked package query: 99 checked, zero advisory matches at development review time, not comprehensive assurance. Tests use publicly known synthetic test vectors or ephemeral OpenSSH keys in private temporary directories with agent environment removed. No production key provisioning, production trust, release signing, encryption, independent audit, or cross-platform qualification. The standard signer is external, and GoreeMark currently implements verification and authenticated retrieval/rendering rather than a private-key signing API.
