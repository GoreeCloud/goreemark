//! Standard binary age v1 envelope over exact canonical GMDX bytes.
//! Classic X25519 compatibility profile; no passwords, plugins or SSH recipients.
//! No key storage, generation, IO or automatic trust.
#![allow(deprecated)] // age 0.13 classic X25519 compatibility API.
use crate::package::{Package, PackageError, MAX_ARCHIVE};
use age::{x25519, Decryptor, Encryptor};
use std::{
    collections::BTreeSet,
    fmt,
    io::{Read, Write},
};
use zeroize::Zeroizing;

pub const MAX_RECIPIENTS: usize = 8;
pub const MAX_CIPHERTEXT: usize = MAX_ARCHIVE + 64 * 1024;
pub const MAX_HEADER: usize = 16 * 1024;
pub const MAX_IDENTITY_FILE: usize = 4096;
const PREFIX: &[u8] = b"age-encryption.org/v1\n";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfidentialError {
    Limit,
    Recipient,
    Duplicate,
    Identity,
    Profile,
    Encrypt,
    Decrypt,
    Package(PackageError),
}
impl fmt::Display for ConfidentialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Package(e) => write!(f, "confidential package: {e}"),
            _ => f.write_str(match self {
                Self::Limit => "confidential package limit exceeded",
                Self::Recipient => "invalid classic age recipient",
                Self::Duplicate => "duplicate age recipient",
                Self::Identity => "invalid age identity",
                Self::Profile => "unsupported age envelope profile",
                Self::Encrypt => "age encryption failed",
                Self::Decrypt => "age decryption or integrity verification failed",
                Self::Package(_) => unreachable!(),
            }),
        }
    }
}
impl std::error::Error for ConfidentialError {}
/// Secret key has no Debug or display implementation here.
pub struct Identity(x25519::Identity);
impl Identity {
    /// Accept exactly one classic identity, optionally with comments/blank lines.
    /// Caller owns and should clear input bytes.
    pub fn parse(bytes: &[u8]) -> Result<Self, ConfidentialError> {
        if bytes.len() > MAX_IDENTITY_FILE {
            return Err(ConfidentialError::Limit);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| ConfidentialError::Identity)?;
        let mut key = None;
        for line in text.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if key.is_some() || !line.starts_with("AGE-SECRET-KEY-") || line.len() > 128 {
                return Err(ConfidentialError::Identity);
            }
            key = Some(
                line.parse::<x25519::Identity>()
                    .map_err(|_| ConfidentialError::Identity)?,
            );
        }
        Ok(Self(key.ok_or(ConfidentialError::Identity)?))
    }
}
pub fn encrypt(bytes: &[u8], recipients: &[&str]) -> Result<Vec<u8>, ConfidentialError> {
    if bytes.len() > MAX_ARCHIVE || recipients.is_empty() || recipients.len() > MAX_RECIPIENTS {
        return Err(ConfidentialError::Limit);
    }
    encrypt_checked(bytes, recipients, MAX_ARCHIVE, || {
        Package::open(bytes)
            .map(|_| ())
            .map_err(ConfidentialError::Package)
    })
}
pub(crate) fn encrypt_payload(
    bytes: &[u8],
    recipients: &[&str],
    limit: usize,
) -> Result<Vec<u8>, ConfidentialError> {
    encrypt_checked(bytes, recipients, limit, || Ok(()))
}
fn encrypt_checked(
    bytes: &[u8],
    recipients: &[&str],
    limit: usize,
    check: impl FnOnce() -> Result<(), ConfidentialError>,
) -> Result<Vec<u8>, ConfidentialError> {
    if bytes.len() > limit || recipients.is_empty() || recipients.len() > MAX_RECIPIENTS {
        return Err(ConfidentialError::Limit);
    }
    let mut parsed = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in recipients {
        if raw.len() > 128 || !raw.starts_with("age1") {
            return Err(ConfidentialError::Recipient);
        }
        let r = raw
            .parse::<x25519::Recipient>()
            .map_err(|_| ConfidentialError::Recipient)?;
        if r.to_string() != *raw {
            return Err(ConfidentialError::Recipient);
        }
        if !seen.insert(r.to_string()) {
            return Err(ConfidentialError::Duplicate);
        }
        parsed.push(r);
    }
    check()?;
    let enc = Encryptor::with_recipients(parsed.iter().map(|r| r as &dyn age::Recipient))
        .map_err(|_| ConfidentialError::Encrypt)?;
    let mut result = Vec::new();
    let mut writer = enc
        .wrap_output(&mut result)
        .map_err(|_| ConfidentialError::Encrypt)?;
    writer
        .write_all(bytes)
        .map_err(|_| ConfidentialError::Encrypt)?;
    writer.finish().map_err(|_| ConfidentialError::Encrypt)?;
    if result.len() > limit + 64 * 1024 {
        return Err(ConfidentialError::Limit);
    }
    Ok(result)
}
/// Bound header framing before invoking the established age parser. This is
/// not a cryptographic parser; all header and payload authentication is age's.
fn preflight(bytes: &[u8]) -> Result<(), ConfidentialError> {
    if bytes.len() > MAX_CIPHERTEXT {
        return Err(ConfidentialError::Limit);
    }
    if !bytes.starts_with(PREFIX) {
        return Err(ConfidentialError::Profile);
    }
    let header = &bytes[..bytes.len().min(MAX_HEADER)];
    let start = header
        .windows(5)
        .position(|w| w == b"\n--- ")
        .ok_or(ConfidentialError::Profile)?;
    let end = header[start + 1..]
        .iter()
        .position(|b| *b == b'\n')
        .ok_or(ConfidentialError::Profile)?;
    if end == 0 {
        return Err(ConfidentialError::Profile);
    }
    Ok(())
}
/// Fully authenticate and read to EOF before validating and returning bytes.
/// Returned plaintext is zeroized on drop; other parser/host copies are not
/// guaranteed erased. Sender identity is NOT established by age encryption.
pub fn decrypt(bytes: &[u8], identity: &Identity) -> Result<Zeroizing<Vec<u8>>, ConfidentialError> {
    let plaintext = decrypt_payload(bytes, identity, MAX_ARCHIVE)?;
    Package::open(&plaintext).map_err(ConfidentialError::Package)?;
    Ok(plaintext)
}
pub(crate) fn decrypt_payload(
    bytes: &[u8],
    identity: &Identity,
    limit: usize,
) -> Result<Zeroizing<Vec<u8>>, ConfidentialError> {
    if bytes.len() > limit + 64 * 1024 {
        return Err(ConfidentialError::Limit);
    }
    preflight(bytes)?;
    let dec = Decryptor::new_buffered(bytes).map_err(|_| ConfidentialError::Decrypt)?;
    if dec.is_scrypt() {
        return Err(ConfidentialError::Profile);
    }
    let mut reader = dec
        .decrypt(std::iter::once(&identity.0 as &dyn age::Identity))
        .map_err(|_| ConfidentialError::Decrypt)?;
    let mut plaintext = Zeroizing::new(Vec::new());
    (&mut reader)
        .take((limit + 1) as u64)
        .read_to_end(&mut plaintext)
        .map_err(|_| ConfidentialError::Decrypt)?;
    if plaintext.len() > limit {
        return Err(ConfidentialError::Limit);
    }
    Ok(plaintext)
}
