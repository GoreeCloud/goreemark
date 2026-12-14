//! Explicit, reversible import of the subset with unchanged parser semantics.
//! No files are written and no document links are followed.
use crate::{Document, Profile, MARKER, MAX_SOURCE};
use std::fmt;

const PREFIX: &str = "<!-- goreemark:0.1 -->\n\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationError {
    Source,
    Profile,
    Limit,
    Fidelity,
    Envelope,
}
impl fmt::Display for MigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Source => "invalid document source",
            Self::Profile => "expected unmarked Markdown source",
            Self::Limit => "converted source exceeds limit",
            Self::Fidelity => "conversion would change document semantics",
            Self::Envelope => "not an exact reversible Markdown-compatible envelope",
        })
    }
}
impl std::error::Error for MigrationError {}

/// Only admits imports with identical semantic parser events and inert HTML.
/// Every original byte is retained after a fixed, reversible prefix.
pub fn import_markdown(bytes: &[u8]) -> Result<String, MigrationError> {
    let before = Document::parse(bytes).map_err(|_| MigrationError::Source)?;
    if before.profile() != Profile::Markdown {
        return Err(MigrationError::Profile);
    }
    if bytes.len() > MAX_SOURCE - PREFIX.len() {
        return Err(MigrationError::Limit);
    }
    debug_assert!(PREFIX.starts_with(MARKER));
    let candidate = format!("{PREFIX}{}", before.source());
    let after = Document::parse(candidate.as_bytes()).map_err(|_| MigrationError::Fidelity)?;
    if after.profile() != Profile::GoreeMark01
        || !after.components().is_empty()
        || !before.parser().eq(after.parser())
        || before.render_html().map_err(|_| MigrationError::Fidelity)?
            != after.render_html().map_err(|_| MigrationError::Fidelity)?
    {
        return Err(MigrationError::Fidelity);
    }
    Ok(candidate)
}
/// Export only if reimporting the unwrapped bytes reconstructs the exact input.
/// This is not a general advanced GoreeMark-to-Markdown conversion.
pub fn export_markdown(bytes: &[u8]) -> Result<&[u8], MigrationError> {
    let source = std::str::from_utf8(bytes).map_err(|_| MigrationError::Source)?;
    if bytes.len() > MAX_SOURCE {
        return Err(MigrationError::Limit);
    }
    let body = source
        .strip_prefix(PREFIX)
        .ok_or(MigrationError::Envelope)?;
    if import_markdown(body.as_bytes())?.as_bytes() != bytes {
        return Err(MigrationError::Envelope);
    }
    Ok(body.as_bytes())
}
