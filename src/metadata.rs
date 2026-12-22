//! Strict, local-only document metadata. Values are never evaluated or rendered.
use crate::Error;
use std::{collections::BTreeMap, ops::Range};

pub const META_OPEN: &str = "<!-- gmd:meta";
pub const MAX_METADATA: usize = 8192;
const MAX_VALUE: usize = 1024;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Title,
    Description,
    Language,
    Author,
    Tags,
    Id,
}
impl Key {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "title" => Some(Self::Title),
            "description" => Some(Self::Description),
            "language" => Some(Self::Language),
            "author" => Some(Self::Author),
            "tags" => Some(Self::Tags),
            "id" => Some(Self::Id),
            _ => None,
        }
    }
}
#[derive(Debug, Default)]
pub struct Metadata<'a> {
    fields: BTreeMap<Key, &'a str>,
    span: Option<Range<usize>>,
}
impl<'a> Metadata<'a> {
    pub fn get(&self, key: Key) -> Option<&'a str> {
        self.fields.get(&key).copied()
    }
    pub fn keys(&self) -> impl Iterator<Item = Key> + '_ {
        self.fields.keys().copied()
    }
    pub fn span(&self) -> Option<Range<usize>> {
        self.span.clone()
    }
    pub(crate) fn parse(source: &'a str, start: usize) -> Result<(Self, usize), Error> {
        let mut lines = source[start..].split_inclusive('\n');
        let Some(first) = lines.next() else {
            return Ok((Self::default(), start));
        };
        fn line(s: &str) -> &str {
            let s = s.strip_suffix('\n').unwrap_or(s);
            s.strip_suffix('\r').unwrap_or(s)
        }
        if line(first) != META_OPEN {
            return Ok((Self::default(), start));
        }
        let mut pos = start + first.len();
        let mut fields = BTreeMap::new();
        for raw in lines {
            pos += raw.len();
            if pos - start > MAX_METADATA {
                return Err(Error::InvalidMetadata);
            }
            let current = line(raw);
            if current == "-->" {
                if fields.is_empty() {
                    return Err(Error::InvalidMetadata);
                }
                return Ok((
                    Self {
                        fields,
                        span: Some(start..pos),
                    },
                    pos,
                ));
            }
            let (name, value) = current.split_once(": ").ok_or(Error::InvalidMetadata)?;
            let key = Key::parse(name).ok_or(Error::InvalidMetadata)?;
            if value.is_empty()
                || value.len() > MAX_VALUE
                || value.trim() != value
                || value.contains("--")
                || value.chars().any(char::is_control)
                || fields.insert(key, value).is_some()
            {
                return Err(Error::InvalidMetadata);
            }
            if key == Key::Id && !crate::identity::valid(value) {
                return Err(Error::InvalidMetadata);
            }
            if key == Key::Language
                && (!value.is_ascii()
                    || !value.split('-').all(|part| {
                        !part.is_empty()
                            && part.len() <= 8
                            && part.bytes().all(|b| b.is_ascii_alphanumeric())
                    }))
            {
                return Err(Error::InvalidMetadata);
            }
        }
        Err(Error::InvalidMetadata)
    }
}
