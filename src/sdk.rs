//! Byte-oriented preview API for platform adapters. No URI resolution,
//! credentials discovery, filesystem, network, persistence, or implicit fallback.
use crate::{
    authentication::{AuthenticatedPackage, TrustedKey},
    confidential::{self, Identity},
    package::Package,
    viewer, Document,
};
use serde_json::{json, Value};
use std::fmt;

pub enum PreviewInput<'a> {
    Source(&'a [u8]),
    Package(&'a [u8]),
    Authenticated {
        archive: &'a [u8],
        signature: &'a [u8],
        trusted: &'a TrustedKey,
    },
    Encrypted {
        envelope: &'a [u8],
        identity: &'a Identity,
    },
    EncryptedAuthenticated {
        envelope: &'a [u8],
        identity: &'a Identity,
        signature: &'a [u8],
        trusted: &'a TrustedKey,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trust {
    Source,
    IntegrityOnly,
    Authenticated(String),
    Decrypted,
    DecryptedAuthenticated(String),
}
impl Trust {
    pub fn label(&self) -> String {
        match self {
            Self::Source => "Local source (not authenticated)".into(),
            Self::IntegrityOnly => "Package integrity only (not authenticated)".into(),
            Self::Authenticated(f) => format!("Authenticated signer {f}"),
            Self::Decrypted => "Decrypted package (sender not authenticated)".into(),
            Self::DecryptedAuthenticated(f) => {
                format!("Decrypted package · Authenticated signer {f}")
            }
        }
    }
}
#[derive(Debug)]
pub struct Preview {
    pub trust: Trust,
    pub document: Value,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewError {
    Source,
    Package,
    Authentication,
    Decryption,
    Model,
}
impl fmt::Display for PreviewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Source => "invalid source",
            Self::Package => "invalid package",
            Self::Authentication => "authentication failed",
            Self::Decryption => "decryption failed",
            Self::Model => "preview model rejected",
        })
    }
}
impl std::error::Error for PreviewError {}
fn from_source(
    bytes: &[u8],
    package: Option<&Package>,
    trust: Trust,
) -> Result<Preview, PreviewError> {
    let d = Document::parse(bytes).map_err(|_| PreviewError::Source)?;
    let document = viewer::model(&d, package).map_err(|_| PreviewError::Model)?;
    Ok(Preview { trust, document })
}
fn archive(bytes: &[u8], trust: Trust) -> Result<Preview, PreviewError> {
    let p = Package::open(bytes).map_err(|_| PreviewError::Package)?;
    from_source(p.document(), Some(&p), trust)
}
fn signed(
    bytes: &[u8],
    signature: &[u8],
    trusted: &TrustedKey,
    encrypted: bool,
) -> Result<Preview, PreviewError> {
    let p = AuthenticatedPackage::open(bytes, signature, trusted)
        .map_err(|_| PreviewError::Authentication)?;
    let fingerprint = p.signer_fingerprint().to_string();
    let trust = if encrypted {
        Trust::DecryptedAuthenticated(fingerprint)
    } else {
        Trust::Authenticated(fingerprint)
    };
    from_source(p.package().document(), Some(p.package()), trust)
}
/// The explicit input variant is authoritative; failure never tries another mode.
/// Preview is an owned static snapshot; interactive form sessions need a host.
pub fn preview(input: PreviewInput<'_>) -> Result<Preview, PreviewError> {
    match input {
        PreviewInput::Source(bytes) => from_source(bytes, None, Trust::Source),
        PreviewInput::Package(bytes) => archive(bytes, Trust::IntegrityOnly),
        PreviewInput::Authenticated {
            archive,
            signature,
            trusted,
        } => signed(archive, signature, trusted, false),
        PreviewInput::Encrypted { envelope, identity } => {
            let plain =
                confidential::decrypt(envelope, identity).map_err(|_| PreviewError::Decryption)?;
            archive(&plain, Trust::Decrypted)
        }
        PreviewInput::EncryptedAuthenticated {
            envelope,
            identity,
            signature,
            trusted,
        } => {
            let plain =
                confidential::decrypt(envelope, identity).map_err(|_| PreviewError::Decryption)?;
            signed(&plain, signature, trusted, true)
        }
    }
}
impl Preview {
    /// Versioned data-only model, using the same native viewer block schema.
    pub fn into_json(self) -> Result<Vec<u8>, PreviewError> {
        let result = serde_json::to_vec(
            &json!({"version":1,"trust":self.trust.label(),"document":self.document}),
        )
        .map_err(|_| PreviewError::Model)?;
        if result.len() > viewer::MAX_MODEL {
            return Err(PreviewError::Model);
        }
        Ok(result)
    }
}
