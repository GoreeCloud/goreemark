//! Experimental canonical stored ZIP container. Never extracts to the filesystem.
//! Without the feature `packages` no package can be opened or made; the types stay.
#![cfg_attr(not(feature = "packages"), allow(dead_code))]
use crate::{Document, Profile, MAX_SOURCE};
use sha2::{Digest, Sha256};
#[cfg(feature = "packages")]
use std::io::{Cursor, Read, Write};
use std::{collections::BTreeMap, fmt};
#[cfg(feature = "packages")]
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

pub const MAX_ARCHIVE: usize = 8 * 1024 * 1024;
pub const MAX_TOTAL: usize = 4 * 1024 * 1024;
pub const MAX_RESOURCE: usize = 1024 * 1024;
pub const MAX_RESOURCES: usize = 16;
pub const MAX_MANIFEST: usize = 4096;
pub const DOCUMENT: &str = "document.gmd";
pub const MANIFEST: &str = "manifest.txt";
const PREFIX: &str = "resources/";
const VERSION: &str = "gmdx:1\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageError {
    Limit,
    Name,
    Duplicate,
    Archive,
    Manifest,
    Integrity,
    Document,
    NonCanonical,
    Missing,
}
impl fmt::Display for PackageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Limit => "package resource limit exceeded",
            Self::Name => "invalid package resource name",
            Self::Duplicate => "duplicate package entry",
            Self::Archive => "unsupported or invalid ZIP archive",
            Self::Manifest => "invalid or unsupported package manifest",
            Self::Integrity => "package integrity mismatch",
            Self::Document => "package document is not a valid GoreeMark profile",
            Self::NonCanonical => "package is not canonical stored ZIP",
            Self::Missing => "package entry not found",
        })
    }
}
impl std::error::Error for PackageError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub size: usize,
    pub sha256: String,
}
#[derive(Debug)]
pub struct Package {
    files: BTreeMap<String, Vec<u8>>,
    entries: Vec<Entry>,
}
pub(crate) fn valid_resource_name(name: &str) -> bool {
    // Flat portable lower-case ASCII names; no hidden files, separators or devices.
    let Some(first) = name.bytes().next() else {
        return false;
    };
    let stem = name.split('.').next().unwrap_or("");
    name.len() <= 64
        && first.is_ascii_alphanumeric()
        && name.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.')
        })
        && !name.ends_with('.')
        && !name.contains("..")
        && !matches!(
            stem,
            "con"
                | "prn"
                | "aux"
                | "nul"
                | "com1"
                | "com2"
                | "com3"
                | "com4"
                | "com5"
                | "com6"
                | "com7"
                | "com8"
                | "com9"
                | "lpt1"
                | "lpt2"
                | "lpt3"
                | "lpt4"
                | "lpt5"
                | "lpt6"
                | "lpt7"
                | "lpt8"
                | "lpt9"
        )
}
fn limit(name: &str) -> Result<usize, PackageError> {
    match name {
        DOCUMENT => Ok(MAX_SOURCE),
        MANIFEST => Ok(MAX_MANIFEST),
        _ if name.strip_prefix(PREFIX).is_some_and(valid_resource_name) => Ok(MAX_RESOURCE),
        _ => Err(PackageError::Name),
    }
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn entries(files: &BTreeMap<String, Vec<u8>>) -> Vec<Entry> {
    files
        .iter()
        .map(|(name, data)| Entry {
            name: name.clone(),
            size: data.len(),
            sha256: hash(data),
        })
        .collect()
}
fn manifest(entries: &[Entry]) -> Vec<u8> {
    let mut s = String::from(VERSION);
    for entry in entries {
        s.push_str(&format!("{} {} {}\n", entry.sha256, entry.size, entry.name));
    }
    s.into_bytes()
}
fn check_document(bytes: &[u8]) -> Result<(), PackageError> {
    let doc = Document::parse(bytes).map_err(|_| PackageError::Document)?;
    if doc.profile() != Profile::GoreeMark01 {
        return Err(PackageError::Document);
    }
    Ok(())
}
#[cfg(feature = "packages")]
fn encode(files: &BTreeMap<String, Vec<u8>>, manifest: &[u8]) -> Result<Vec<u8>, PackageError> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(zip::DateTime::default())
        .unix_permissions(0o600);
    writer
        .start_file(MANIFEST, options)
        .map_err(|_| PackageError::Archive)?;
    writer
        .write_all(manifest)
        .map_err(|_| PackageError::Archive)?;
    for (name, data) in files {
        writer
            .start_file(name, options)
            .map_err(|_| PackageError::Archive)?;
        writer.write_all(data).map_err(|_| PackageError::Archive)?;
    }
    let bytes = writer
        .finish()
        .map_err(|_| PackageError::Archive)?
        .into_inner();
    if bytes.len() > MAX_ARCHIVE {
        return Err(PackageError::Limit);
    }
    Ok(bytes)
}
#[cfg(feature = "packages")]
/// Build only from explicit byte slices. No filesystem, network or compression.
pub fn pack(document: &[u8], resources: &[(&str, &[u8])]) -> Result<Vec<u8>, PackageError> {
    if document.len() > MAX_SOURCE || resources.len() > MAX_RESOURCES {
        return Err(PackageError::Limit);
    }
    check_document(document)?;
    let mut files = BTreeMap::new();
    let mut total = document.len();
    files.insert(DOCUMENT.to_owned(), document.to_vec());
    for (name, data) in resources {
        if !valid_resource_name(name) {
            return Err(PackageError::Name);
        }
        if data.len() > MAX_RESOURCE {
            return Err(PackageError::Limit);
        }
        total = total.checked_add(data.len()).ok_or(PackageError::Limit)?;
        if total > MAX_TOTAL {
            return Err(PackageError::Limit);
        }
        if files
            .insert(format!("{PREFIX}{name}"), data.to_vec())
            .is_some()
        {
            return Err(PackageError::Duplicate);
        }
    }
    encode(&files, &manifest(&entries(&files)))
}
// ZIP end-of-central-directory preflight. The restricted v1 profile uses
// single-disk ZIP32 with an empty comment. Bound the declared entry count
// before handing any data to the general-purpose archive parser.
fn footer_count(bytes: &[u8]) -> Result<usize, PackageError> {
    let tail = bytes
        .get(bytes.len().checked_sub(22).ok_or(PackageError::Archive)?..)
        .ok_or(PackageError::Archive)?;
    if &tail[..4] != b"PK\x05\x06" || tail[4..8] != [0; 4] || tail[20..22] != [0; 2] {
        return Err(PackageError::Archive);
    }
    let count = u16::from_le_bytes([tail[10], tail[11]]) as usize;
    if !(2..=MAX_RESOURCES + 2).contains(&count) {
        return Err(PackageError::Limit);
    }
    if tail[8..10] != tail[10..12] {
        return Err(PackageError::Archive);
    }
    let size =
        u32::from_le_bytes(tail[12..16].try_into().map_err(|_| PackageError::Archive)?) as usize;
    let start =
        u32::from_le_bytes(tail[16..20].try_into().map_err(|_| PackageError::Archive)?) as usize;
    if start.checked_add(size) != Some(bytes.len() - 22) || size < count * 46 {
        return Err(PackageError::Archive);
    }
    Ok(count)
}
impl Package {
    #[cfg(feature = "packages")]
    /// Validates all entries, digests, document and canonical archive bytes before
    /// exposing any data. Hashes establish consistency, not origin/authenticity.
    pub fn open(bytes: &[u8]) -> Result<Self, PackageError> {
        if bytes.len() > MAX_ARCHIVE {
            return Err(PackageError::Limit);
        }
        let count = footer_count(bytes)?;
        let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| PackageError::Archive)?;
        if archive.has_duplicate_names() {
            return Err(PackageError::Duplicate);
        }
        if archive.len() != count {
            return Err(PackageError::Archive);
        }
        if archive.offset() != 0
            || !archive.comment().is_empty()
            || archive
                .has_overlapping_entries()
                .map_err(|_| PackageError::Archive)?
        {
            return Err(PackageError::Archive);
        }
        let mut files = BTreeMap::new();
        let mut total = 0usize;
        for index in 0..archive.len() {
            // Inspect metadata before opening a decoder. Only Stored is admitted.
            let meta = archive
                .by_index_data(index)
                .map_err(|_| PackageError::Archive)?;
            let name = std::str::from_utf8(meta.name_raw())
                .map_err(|_| PackageError::Name)?
                .to_owned();
            let max = limit(&name)?;
            if !meta.is_file()
                || meta.encrypted()
                || meta.compression() != CompressionMethod::Stored
                || meta.compressed_size() != meta.size()
                || meta
                    .unix_mode()
                    .is_some_and(|m| m & 0o170000 != 0o100000 || m & 0o7000 != 0)
            {
                return Err(PackageError::Archive);
            }
            let size = usize::try_from(meta.size()).map_err(|_| PackageError::Limit)?;
            if size > max {
                return Err(PackageError::Limit);
            }
            total = total.checked_add(size).ok_or(PackageError::Limit)?;
            if total > MAX_TOTAL + MAX_MANIFEST {
                return Err(PackageError::Limit);
            }
            let mut data = Vec::new();
            archive
                .by_index(index)
                .map_err(|_| PackageError::Archive)?
                .take((max + 1) as u64)
                .read_to_end(&mut data)
                .map_err(|_| PackageError::Integrity)?;
            if data.len() != size {
                return Err(PackageError::Integrity);
            }
            if files.insert(name, data).is_some() {
                return Err(PackageError::Duplicate);
            }
        }
        let supplied = files.remove(MANIFEST).ok_or(PackageError::Manifest)?;
        if !supplied.starts_with(VERSION.as_bytes()) {
            return Err(PackageError::Manifest);
        }
        if files.values().map(Vec::len).sum::<usize>() > MAX_TOTAL {
            return Err(PackageError::Limit);
        }
        let document = files.get(DOCUMENT).ok_or(PackageError::Document)?;
        let entries = entries(&files);
        if supplied != manifest(&entries) {
            return Err(PackageError::Integrity);
        }
        check_document(document)?;
        // Strict v1: re-encoding must match the exact input, rejecting hidden
        // trailing bytes, extra fields, local/central mismatches and noncanonical
        // metadata. General ZIP interoperability is deliberately not promised.
        if encode(&files, &supplied)? != bytes {
            return Err(PackageError::NonCanonical);
        }
        Ok(Self { files, entries })
    }
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
    pub fn get(&self, name: &str) -> Result<&[u8], PackageError> {
        self.files
            .get(name)
            .map(Vec::as_slice)
            .ok_or(PackageError::Missing)
    }
    /// Resolve only explicitly referenced, admitted PNG images from this verified package.
    pub fn render_html(&self) -> Result<String, crate::Error> {
        Document::parse(self.document())?.render_with_package(Some(self))
    }
    pub fn document(&self) -> &[u8] {
        &self.files[DOCUMENT]
    }
}
