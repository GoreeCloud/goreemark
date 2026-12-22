//! Detached OpenSSH SSHSIG verification of exact GMDX and revision record bytes.
//! No private keys, signing agent, filesystem, trust discovery or network.
use crate::package::{Package, PackageError, MAX_ARCHIVE};
use ed25519_dalek::{Signature, VerifyingKey};
use ssh_key::{Algorithm, HashAlg, PublicKey, SshSig};
use std::fmt;

pub const NAMESPACE: &str = "goreemark-gmdx-v1";
/// Separate purpose: a package signature is never valid for a revision record.
pub const REVISION_NAMESPACE: &str = "goreemark-gmdrev-v1";
pub const MAX_PUBLIC_KEY: usize = 1024;
pub const MAX_SIGNATURE: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthError {
    Limit,
    Key,
    Signature,
    Profile,
    Untrusted,
    Invalid,
    Package(PackageError),
}
impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Package(e) => write!(f, "authenticated package: {e}"),
            _ => f.write_str(match self {
                Self::Limit => "authentication input exceeds limit",
                Self::Key => "invalid trusted Ed25519 public key",
                Self::Signature => "invalid SSHSIG encoding",
                Self::Profile => "unsupported signature profile or purpose",
                Self::Untrusted => "signature does not match the supplied trusted key",
                Self::Invalid => "signature verification failed",
                Self::Package(_) => unreachable!(),
            }),
        }
    }
}
impl std::error::Error for AuthError {}

#[derive(Debug)]
pub struct TrustedKey {
    key: PublicKey,
    verifier: VerifyingKey,
}
impl TrustedKey {
    /// Caller establishes trust externally. This only admits a single raw
    /// OpenSSH Ed25519 public-key line, not a certificate or trust list.
    pub fn parse(bytes: &[u8]) -> Result<Self, AuthError> {
        if bytes.len() > MAX_PUBLIC_KEY {
            return Err(AuthError::Limit);
        }
        let line = std::str::from_utf8(bytes).map_err(|_| AuthError::Key)?;
        let line = line.strip_suffix('\n').unwrap_or(line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        if !line.starts_with("ssh-ed25519 ") || line.chars().any(char::is_control) {
            return Err(AuthError::Key);
        }
        let key = PublicKey::from_openssh(line).map_err(|_| AuthError::Key)?;
        let ed = key.key_data().ed25519().ok_or(AuthError::Key)?;
        let verifier = VerifyingKey::try_from(ed).map_err(|_| AuthError::Key)?;
        if verifier.is_weak() {
            return Err(AuthError::Key);
        }
        Ok(Self { key, verifier })
    }
    pub fn fingerprint(&self) -> String {
        self.key.fingerprint(HashAlg::Sha256).to_string()
    }
}

/// Returned only after signature validation and all existing GMDX admission.
/// The owned package is the exact verified snapshot; callers need not reopen a path.
#[derive(Debug)]
pub struct AuthenticatedPackage {
    package: Package,
    signer_fingerprint: String,
}
/// Verify a detached signature over exact bytes for one fixed purpose.
/// Success identifies the supplied key only, not a person, time or permission.
pub fn verify_detached(
    bytes: &[u8],
    signature: &[u8],
    trusted: &TrustedKey,
    namespace: &str,
) -> Result<(), AuthError> {
    if signature.len() > MAX_SIGNATURE {
        return Err(AuthError::Limit);
    }
    let armor = std::str::from_utf8(signature).map_err(|_| AuthError::Signature)?;
    let mut lines = armor.lines();
    if lines.next() != Some("-----BEGIN SSH SIGNATURE-----") {
        return Err(AuthError::Signature);
    }
    let mut ended = false;
    let mut count = 0;
    for line in lines {
        if ended {
            return Err(AuthError::Signature);
        }
        if line == "-----END SSH SIGNATURE-----" {
            ended = true;
            continue;
        }
        if line.is_empty()
            || !line
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
        {
            return Err(AuthError::Signature);
        }
        count += 1;
    }
    if !ended || count == 0 {
        return Err(AuthError::Signature);
    }
    let sig = SshSig::from_pem(signature).map_err(|_| AuthError::Signature)?;
    if sig.version() != SshSig::VERSION
        || sig.algorithm() != Algorithm::Ed25519
        || sig.namespace() != namespace
        || sig.hash_alg() != HashAlg::Sha512
        || !sig.reserved().is_empty()
    {
        return Err(AuthError::Profile);
    }
    if sig.public_key() != trusted.key.key_data() {
        return Err(AuthError::Untrusted);
    }
    // Use the SSHSIG implementation to construct the standardized
    // signed message. Use dalek's strict verification to reject low-order
    // points, rather than inventing any signature encoding or primitive.
    let message =
        SshSig::signed_data(namespace, HashAlg::Sha512, bytes).map_err(|_| AuthError::Invalid)?;
    let signature =
        Signature::from_slice(sig.signature_bytes()).map_err(|_| AuthError::Signature)?;
    trusted
        .verifier
        .verify_strict(&message, &signature)
        .map_err(|_| AuthError::Invalid)
}
impl AuthenticatedPackage {
    pub fn open(bytes: &[u8], signature: &[u8], trusted: &TrustedKey) -> Result<Self, AuthError> {
        if bytes.len() > MAX_ARCHIVE {
            return Err(AuthError::Limit);
        }
        verify_detached(bytes, signature, trusted, NAMESPACE)?;
        let package = Package::open(bytes).map_err(AuthError::Package)?;
        Ok(Self {
            package,
            signer_fingerprint: trusted.fingerprint(),
        })
    }
    pub fn signer_fingerprint(&self) -> &str {
        &self.signer_fingerprint
    }
    pub fn package(&self) -> &Package {
        &self.package
    }
}
