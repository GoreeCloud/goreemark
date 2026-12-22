//! Optional stable document identifier stored in the metadata header.
//! It names a document across revisions and copies. It is not a secret, a
//! signature, a proof of origin or a permission.
use crate::{
    metadata::{Key, META_OPEN},
    Document, Profile,
};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityError {
    Source,
    Profile,
    Format,
    Present,
    Missing,
    Fidelity,
}
impl fmt::Display for IdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Source => "invalid document source",
            Self::Profile => "document identity requires GoreeMark source",
            Self::Format => "document identity must be a canonical random UUID",
            Self::Present => "document already has an identity",
            Self::Missing => "document has no identity",
            Self::Fidelity => "identity change would exceed limits or alter other content",
        })
    }
}
impl std::error::Error for IdentityError {}

/// Lowercase RFC 9562 version 4 form only. Other versions can embed a time,
/// host or name, so they are not accepted.
pub fn valid(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            14 => b == b'4',
            19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
            _ => matches!(b, b'0'..=b'9' | b'a'..=b'f'),
        })
}
/// Format caller-supplied random bytes. The library itself has no entropy source.
pub fn from_random(mut bytes: [u8; 16]) -> String {
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}
fn admitted(bytes: &[u8]) -> Result<Document<'_>, IdentityError> {
    let document = Document::parse(bytes).map_err(|_| IdentityError::Source)?;
    if document.profile() != Profile::GoreeMark01 {
        return Err(IdentityError::Profile);
    }
    Ok(document)
}
pub fn get(bytes: &[u8]) -> Result<Option<String>, IdentityError> {
    Ok(admitted(bytes)?.metadata().get(Key::Id).map(str::to_owned))
}
/// Return a candidate with a new identity. Every other byte is preserved.
pub fn assign(bytes: &[u8], id: &str) -> Result<String, IdentityError> {
    if !valid(id) {
        return Err(IdentityError::Format);
    }
    let before = admitted(bytes)?;
    if before.metadata().get(Key::Id).is_some() {
        return Err(IdentityError::Present);
    }
    let source = before.source();
    let (marker, rest) = match source.find('\n') {
        Some(end) => source.split_at(end + 1),
        None => (source, ""),
    };
    let newline = if marker.ends_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let candidate = if before.metadata().span().is_some() {
        let (open, fields) = rest.split_at(rest.find('\n').ok_or(IdentityError::Fidelity)? + 1);
        format!("{marker}{open}id: {id}{newline}{fields}")
    } else {
        let gap = if marker.ends_with('\n') { "" } else { newline };
        format!("{marker}{gap}{META_OPEN}{newline}id: {id}{newline}-->{newline}{rest}")
    };
    check(&before, candidate, Some(id))
}
/// Return a candidate without the identity, for example before sharing a copy.
pub fn remove(bytes: &[u8]) -> Result<String, IdentityError> {
    let before = admitted(bytes)?;
    before
        .metadata()
        .get(Key::Id)
        .ok_or(IdentityError::Missing)?;
    let span = before.metadata().span().ok_or(IdentityError::Fidelity)?;
    let source = before.source();
    let header = &source[span.clone()];
    let kept: String = if before.metadata().keys().count() == 1 {
        String::new()
    } else {
        header
            .split_inclusive('\n')
            .filter(|line| !line.starts_with("id: "))
            .collect()
    };
    let candidate = format!("{}{kept}{}", &source[..span.start], &source[span.end..]);
    check(&before, candidate, None)
}
/// Replace the identity when a copy becomes a separate document.
pub fn renew(bytes: &[u8], id: &str) -> Result<String, IdentityError> {
    if get(bytes)?.as_deref() == Some(id) {
        return Err(IdentityError::Present);
    }
    assign(remove(bytes)?.as_bytes(), id)
}
fn check(
    before: &Document<'_>,
    candidate: String,
    id: Option<&str>,
) -> Result<String, IdentityError> {
    let after = Document::parse(candidate.as_bytes()).map_err(|_| IdentityError::Fidelity)?;
    let others = [
        Key::Title,
        Key::Description,
        Key::Language,
        Key::Author,
        Key::Tags,
    ];
    if after.profile() != before.profile()
        || after.body != before.body
        || after.metadata().get(Key::Id) != id
        || others
            .iter()
            .any(|k| after.metadata().get(*k) != before.metadata().get(*k))
    {
        return Err(IdentityError::Fidelity);
    }
    Ok(candidate)
}
