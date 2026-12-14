//! Linux-only local save-as. Trusted directory; never replaces an existing path.
use crate::{
    editor,
    sdk::{self, PreviewInput},
    MAX_SOURCE,
};
use serde_json::{json, Value};
use std::os::unix::fs::OpenOptionsExt;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};
static COUNTER: AtomicUsize = AtomicUsize::new(0);

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    let m = fs::symlink_metadata(path).map_err(|_| "cannot inspect source")?;
    if !path.is_absolute() || !m.is_file() || m.len() > MAX_SOURCE as u64 {
        return Err("expected bounded absolute regular source path".into());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|_| "cannot open source")?
        .take((MAX_SOURCE + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "cannot read source")?;
    if bytes.len() > MAX_SOURCE {
        return Err("source too large".into());
    }
    Ok(bytes)
}
fn gui_text(bytes: &[u8]) -> Result<(), String> {
    let s = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8")?;
    if s.contains(['\r', '\u{2028}', '\u{2029}']) {
        return Err(
            "graphical editing currently requires LF source without Unicode line separators".into(),
        );
    }
    Ok(())
}
fn model(bytes: &[u8]) -> Result<Value, String> {
    sdk::preview(PreviewInput::Source(bytes))
        .map(|p| p.document)
        .map_err(|e| e.to_string())
}
pub fn open(bytes: &[u8]) -> Result<Value, String> {
    gui_text(bytes)?;
    let revision = editor::revision(bytes);
    let text = editor::prepare(bytes, &revision, bytes).map_err(|e| e.to_string())?;
    Ok(json!({"version":1,"source":text,"revision":revision,"document":model(bytes)?}))
}
pub fn validate(original: &[u8], expected: &str, candidate: &[u8]) -> Result<Value, String> {
    gui_text(original)?;
    gui_text(candidate)?;
    let text = editor::prepare(original, expected, candidate).map_err(|e| e.to_string())?;
    Ok(json!({"version":1,"document":model(text.as_bytes())?}))
}
struct Staged(Option<std::path::PathBuf>);
impl Drop for Staged {
    fn drop(&mut self) {
        if let Some(p) = &self.0 {
            let _ = fs::remove_file(p);
        }
    }
}
/// Publish a fully synced new copy via exclusive hard-link creation.
/// Original remains untouched. On post-publication uncertainty never retry or remove destination.
pub fn save_as(
    original: &Path,
    expected: &str,
    candidate: &[u8],
    dest: &Path,
) -> Result<(), String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmd") {
        return Err("choose an absolute new .gmd destination".into());
    }
    let parent = dest.parent().ok_or("missing destination directory")?;
    if !fs::symlink_metadata(parent)
        .map_err(|_| "invalid destination directory")?
        .is_dir()
    {
        return Err("destination parent must be a trusted regular directory".into());
    }
    if fs::symlink_metadata(dest).is_ok() {
        return Err("destination already exists".into());
    }
    validate(&read(original)?, expected, candidate)?;
    let mut file = None;
    for _ in 0..16 {
        let p = parent.join(format!(
            ".goreemark-stage-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&p)
        {
            Ok(f) => {
                file = Some((Staged(Some(p)), f));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err("cannot stage destination".into()),
        }
    }
    let (mut stage, mut handle) = file.ok_or("cannot allocate staging file")?;
    handle
        .write_all(candidate)
        .and_then(|_| handle.sync_all())
        .map_err(|_| "cannot persist staging bytes")?;
    drop(handle);
    if read(stage.0.as_ref().ok_or("missing staging path")?)? != candidate {
        return Err("staging readback mismatch".into());
    }
    if editor::revision(&read(original)?) != expected {
        return Err("source revision conflict".into());
    }
    fs::hard_link(stage.0.as_ref().ok_or("missing staging path")?, dest).map_err(|_| {
        "publication denied; destination may already exist or filesystem lacks hard links"
    })?;
    if read(dest).ok().as_deref() != Some(candidate) {
        return Err("copy published; readback uncertain; inspect destination before retry".into());
    }
    fs::remove_file(stage.0.take().ok_or("missing staging path")?).map_err(|_| {
        "copy published; staging cleanup uncertain; inspect destination before retry"
    })?;
    File::open(parent)
        .and_then(|f| f.sync_all())
        .map_err(|_| "copy published; directory durability uncertain; inspect before retry")?;
    Ok(())
}
