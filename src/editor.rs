//! Revision-guarded candidate preparation. Persistence belongs to the host.
use crate::{structure::Edit, Document, Profile};
use sha2::{Digest, Sha256};
use std::fmt;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditError {
    Source,
    Conflict,
    Header,
    Invalid,
}
impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Source => "invalid source document",
            Self::Conflict => "source revision conflict",
            Self::Header => "profile or metadata header changed",
            Self::Invalid => "invalid candidate document",
        })
    }
}
impl std::error::Error for EditError {}
/// SHA-256 identifies exact source bytes, not a signer or write permission.
pub fn revision(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
/// Validate a complete edited source against an expected original revision.
/// Does not authorize or perform an overwrite, compare-and-swap or file write.
pub fn prepare(
    original: &[u8],
    expected_revision: &str,
    candidate: &[u8],
) -> Result<String, EditError> {
    let before = Document::parse(original).map_err(|_| EditError::Source)?;
    if before.profile() != Profile::GoreeMark01 {
        return Err(EditError::Source);
    }
    if revision(original) != expected_revision {
        return Err(EditError::Conflict);
    }
    let after = Document::parse(candidate).map_err(|_| EditError::Invalid)?;
    if after.profile() != before.profile()
        || after.body_offset != before.body_offset
        || after.source[..after.body_offset] != before.source[..before.body_offset]
    {
        return Err(EditError::Header);
    }
    let result = before
        .edited(&[Edit {
            span: before.body_offset..before.source.len(),
            expected: before.body,
            replacement: after.body,
        }])
        .map_err(|_| EditError::Invalid)?;
    if result.as_bytes() != candidate {
        return Err(EditError::Invalid);
    }
    // Admission includes the bounded native preview, so an edit does not
    // silently introduce a document that this host model cannot display.
    crate::viewer::model(&after, None).map_err(|_| EditError::Invalid)?;
    Ok(result)
}
