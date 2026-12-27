//! Linux-only local persistence. Save-as never overwrites; guarded replacement is explicit and cooperative.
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
    read_limit(path, MAX_SOURCE)
}
fn read_limit(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let m = fs::symlink_metadata(path).map_err(|_| "cannot inspect source")?;
    if !path.is_absolute() || !m.is_file() || m.len() > limit as u64 {
        return Err("expected bounded absolute regular source path".into());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|_| "cannot open source")?
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "cannot read source")?;
    if bytes.len() > limit {
        return Err("source too large".into());
    }
    Ok(bytes)
}
pub(crate) fn gui_text(bytes: &[u8]) -> Result<(), String> {
    let s = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8")?;
    if s.contains(['\r', '\u{2028}', '\u{2029}']) {
        return Err("editor draft requires LF text without Unicode line separators".into());
    }
    Ok(())
}
pub(crate) fn model(bytes: &[u8]) -> Result<Value, String> {
    sdk::preview(PreviewInput::Source(bytes))
        .map(|p| p.document)
        .map_err(|e| e.to_string())
}
// Qt receives LF text; keep original bytes as revision authority.
pub(crate) fn normalized(original: &[u8]) -> Result<(String, bool), String> {
    let s = std::str::from_utf8(original).map_err(|_| "invalid UTF-8")?;
    let crlf = s.contains("\r\n");
    let lf = s.replace("\r\n", "\n");
    gui_text(lf.as_bytes())?;
    if crlf && lf.replace('\n', "\r\n") != s {
        return Err("mixed line endings cannot be edited without normalization".into());
    }
    Ok((lf, crlf))
}
pub(crate) fn prepare_gui(
    original: &[u8],
    expected: &str,
    candidate: &[u8],
) -> Result<String, String> {
    let (_, crlf) = normalized(original)?;
    gui_text(candidate)?;
    let text = std::str::from_utf8(candidate).map_err(|_| "invalid UTF-8")?;
    let encoded = if crlf {
        text.replace('\n', "\r\n")
    } else {
        text.to_owned()
    };
    if encoded.len() > MAX_SOURCE {
        return Err("encoded draft exceeds byte limit".into());
    }
    editor::prepare(original, expected, encoded.as_bytes()).map_err(|e| e.to_string())
}
pub fn open(bytes: &[u8]) -> Result<Value, String> {
    let (text, crlf) = normalized(bytes)?;
    let revision = editor::revision(bytes);
    editor::prepare(bytes, &revision, bytes).map_err(|e| e.to_string())?;
    Ok(
        json!({"version":1,"source":text,"document_id":crate::identity::get(bytes).map_err(|e| e.to_string())?,"revision":revision,"newline":if crlf{"CRLF"}else{"LF"},"document":model(bytes)?}),
    )
}
pub fn validate(original: &[u8], expected: &str, candidate: &[u8]) -> Result<Value, String> {
    let text = prepare_gui(original, expected, candidate)?;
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
) -> Result<Value, String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmd") {
        return Err("choose an absolute new .gmd destination".into());
    }
    let encoded = prepare_gui(&read(original)?, expected, candidate)?;
    publish(dest, encoded.as_bytes(), MAX_SOURCE, || {
        if editor::revision(&read(original)?) != expected {
            return Err("source revision conflict".into());
        }
        Ok(())
    })?;
    Ok(
        json!({"version":1,"saved":true,"previous_revision":expected,"revision":editor::revision(encoded.as_bytes())}),
    )
}
/// A new document exists only in memory until it is saved. Its fixed text is the
/// revision authority, so the usual edit rules also apply to it.
const NEW_DOCUMENT: &[u8] = b"<!-- goreemark:0.1 -->\n# Untitled\n";
pub fn new_document() -> Result<Value, String> {
    open(NEW_DOCUMENT)
}
pub fn validate_new(candidate: &[u8]) -> Result<Value, String> {
    validate(NEW_DOCUMENT, &editor::revision(NEW_DOCUMENT), candidate)
}
/// First save of a new document. Never replaces an existing file.
pub fn save_new(candidate: &[u8], dest: &Path) -> Result<Value, String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmd") {
        return Err("choose an absolute new .gmd destination".into());
    }
    let previous = editor::revision(NEW_DOCUMENT);
    let encoded = prepare_gui(NEW_DOCUMENT, &previous, candidate)?;
    publish(dest, encoded.as_bytes(), MAX_SOURCE, || Ok(()))?;
    Ok(
        json!({"version":1,"saved":true,"previous_revision":previous,"revision":editor::revision(encoded.as_bytes())}),
    )
}
/// Save a new copy whose only difference is its document identity.
/// The caller supplies the change; the original and any open draft are untouched.
pub fn identity_copy(
    original: &Path,
    expected: &str,
    dest: &Path,
    change: impl FnOnce(&[u8]) -> Result<String, crate::identity::IdentityError>,
) -> Result<Value, String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmd") {
        return Err("choose an absolute new .gmd destination".into());
    }
    let bytes = read(original)?;
    if editor::revision(&bytes) != expected {
        return Err("source revision conflict".into());
    }
    let candidate = change(&bytes).map_err(|e| e.to_string())?;
    let revision = editor::revision(candidate.as_bytes());
    // The copy must be admissible to the editor that will open it.
    editor::prepare(candidate.as_bytes(), &revision, candidate.as_bytes())
        .map_err(|e| e.to_string())?;
    publish(dest, candidate.as_bytes(), MAX_SOURCE, || {
        if editor::revision(&read(original)?) != expected {
            return Err("source revision conflict".into());
        }
        Ok(())
    })?;
    Ok(
        json!({"version":1,"saved":true,"previous_revision":expected,"revision":revision,
        "document_id":crate::identity::get(candidate.as_bytes()).map_err(|e| e.to_string())?}),
    )
}
pub(crate) fn publish(
    dest: &Path,
    candidate: &[u8],
    limit: usize,
    before_publish: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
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
    let mut stage = stage_bytes(parent, candidate, limit)?;
    before_publish()?;
    fs::hard_link(stage.0.as_ref().ok_or("missing staging path")?, dest).map_err(|_| {
        "publication denied; destination may already exist or filesystem lacks hard links"
    })?;
    if read_limit(dest, limit).ok().as_deref() != Some(candidate) {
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

fn stage_bytes(parent: &Path, candidate: &[u8], limit: usize) -> Result<Staged, String> {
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
    let (stage, mut handle) = file.ok_or("cannot allocate staging file")?;
    handle
        .write_all(candidate)
        .and_then(|_| handle.sync_all())
        .map_err(|_| "cannot persist staging bytes")?;
    drop(handle);
    if read_limit(stage.0.as_ref().ok_or("missing staging path")?, limit)? != candidate {
        return Err("staging readback mismatch".into());
    }
    Ok(stage)
}

// Recovery contains untrusted draft text, not an admitted document. No paths or keys.
pub const MAX_RECOVERY: usize = 2 * 1024 * 1024;
pub(crate) fn revision_valid(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn recovery_bytes(revision: &str, draft: &[u8]) -> Result<Vec<u8>, String> {
    if !revision_valid(revision) || draft.len() > MAX_SOURCE {
        return Err("invalid recovery revision or draft length".into());
    }
    gui_text(draft)?;
    let text = std::str::from_utf8(draft).map_err(|_| "invalid UTF-8")?;
    if text
        .chars()
        .any(|c| c.is_control() && c != '\t' && c != '\n')
    {
        return Err("unsupported control in recovery draft".into());
    }
    let bytes=serde_json::to_vec(&json!({"version":1,"kind":"goreemark-recovery","revision":revision,"draft_sha256":editor::revision(draft),"draft":text})).map_err(|_|"recovery encoding failed")?;
    if bytes.len() > MAX_RECOVERY {
        return Err("recovery exceeds limit".into());
    }
    Ok(bytes)
}
pub fn checkpoint(revision: &str, draft: &[u8], dest: &Path) -> Result<(), String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmdrecover") {
        return Err("choose a new absolute .gmdrecover path".into());
    }
    let bytes = recovery_bytes(revision, draft)?;
    publish(dest, &bytes, MAX_RECOVERY, || Ok(()))
}
pub fn recover(path: &Path) -> Result<Value, String> {
    let bytes = read_limit(path, MAX_RECOVERY)?;
    decode_recovery(&bytes)
}
fn decode_recovery(bytes: &[u8]) -> Result<Value, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "invalid recovery record")?;
    let revision = value["revision"].as_str().ok_or("missing revision")?;
    let draft = value["draft"].as_str().ok_or("missing draft")?;
    if zeroize::Zeroizing::new(recovery_bytes(revision, draft.as_bytes())?).as_slice() != bytes {
        return Err("recovery integrity or canonical framing mismatch".into());
    }
    Ok(json!({"version":1,"revision":revision,"source":draft}))
}

/// Encrypt the existing canonical recovery record directly with standard age.
/// Only the ciphertext is staged or published. The record is not a GMDX.
pub fn checkpoint_encrypted(
    revision: &str,
    draft: &[u8],
    dest: &Path,
    recipients: &[&str],
) -> Result<(), String> {
    if !dest.is_absolute()
        || !dest
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".gmdrecover.age"))
    {
        return Err("choose a new absolute .gmdrecover.age path".into());
    }
    let record = zeroize::Zeroizing::new(recovery_bytes(revision, draft)?);
    let envelope = crate::confidential::encrypt_payload(&record, recipients, MAX_RECOVERY)
        .map_err(|e| e.to_string())?;
    publish(dest, &envelope, MAX_RECOVERY + 64 * 1024, || Ok(()))
}
pub fn recover_encrypted(
    path: &Path,
    identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    let envelope = read_limit(path, MAX_RECOVERY + 64 * 1024)?;
    let record = crate::confidential::decrypt_payload(&envelope, identity, MAX_RECOVERY)
        .map_err(|e| e.to_string())?;
    decode_recovery(&record)
}

// Explicit revision records are valid source snapshots, not recovery drafts.
// The parent digest is a recorded association, not an authenticated chain.
const MAX_REVISION_RECORD: usize = 2 * 1024 * 1024;
fn revision_record(parent: &str, source: &[u8]) -> Result<Vec<u8>, String> {
    if !revision_valid(parent) || source.len() > MAX_SOURCE {
        return Err("invalid revision record bounds".into());
    }
    let revision = editor::revision(source);
    editor::prepare(source, &revision, source).map_err(|e| e.to_string())?;
    normalized(source)?;
    let text = std::str::from_utf8(source).map_err(|_| "invalid revision source")?;
    let mut record = json!({
        "version": 1, "kind": "goreemark-revision", "parent": parent,
        "revision": revision, "source": text
    });
    let canonical = serde_json::to_vec(&record).map_err(|_| "revision encoding failed")?;
    record["record_sha256"] = json!(editor::revision(&canonical));
    let result = serde_json::to_vec(&record).map_err(|_| "revision encoding failed")?;
    if result.len() > MAX_REVISION_RECORD {
        return Err("revision record too large".into());
    }
    Ok(result)
}
fn read_revision(path: &Path) -> Result<Value, String> {
    if path.extension().and_then(|x| x.to_str()) != Some("gmdrev") {
        return Err("expected .gmdrev record".into());
    }
    let bytes = read_limit(path, MAX_REVISION_RECORD)?;
    decode_revision(&bytes)
}
fn decode_revision(bytes: &[u8]) -> Result<Value, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "invalid revision record")?;
    let parent = value["parent"].as_str().ok_or("missing parent revision")?;
    let source = value["source"].as_str().ok_or("missing revision source")?;
    if zeroize::Zeroizing::new(revision_record(parent, source.as_bytes())?).as_slice() != bytes {
        return Err("revision integrity or canonical framing mismatch".into());
    }
    Ok(value)
}
pub fn snapshot_revision(
    original: &Path,
    expected: &str,
    draft: &[u8],
    dest: &Path,
) -> Result<Value, String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmdrev") {
        return Err("choose a new absolute .gmdrev path".into());
    }
    let encoded = prepare_gui(&read(original)?, expected, draft)?;
    let record = revision_record(expected, encoded.as_bytes())?;
    publish(dest, &record, MAX_REVISION_RECORD, || {
        if editor::revision(&read(original)?) != expected {
            return Err("source revision conflict".into());
        }
        Ok(())
    })?;
    Ok(
        json!({"version":1,"saved":true,"parent":expected,"revision":editor::revision(encoded.as_bytes())}),
    )
}
pub fn inspect_revision(path: &Path) -> Result<Value, String> {
    inspect_record(&read_revision(path)?)
}
const MAX_SIGNED_HISTORY: usize = 32;
/// Detached signature bytes and the key the caller has chosen to trust for them.
pub struct RevisionSignature {
    pub signature: Vec<u8>,
    pub trusted: crate::authentication::TrustedKey,
}
/// Verify the signature before decoding, then use only the verified bytes.
fn read_signed_revision(path: &Path, proof: &RevisionSignature) -> Result<Value, String> {
    if path.extension().and_then(|x| x.to_str()) != Some("gmdrev") {
        return Err("expected .gmdrev record".into());
    }
    let bytes = read_limit(path, MAX_REVISION_RECORD)?;
    crate::authentication::verify_detached(
        &bytes,
        &proof.signature,
        &proof.trusted,
        crate::authentication::REVISION_NAMESPACE,
    )
    .map_err(|e| e.to_string())?;
    decode_revision(&bytes)
}
/// One signed record. Its recorded parent is a signed claim, not a checked link.
pub fn inspect_revision_signed(path: &Path, proof: &RevisionSignature) -> Result<Value, String> {
    let mut result = inspect_record(&read_signed_revision(path, proof)?)?;
    result["signature_verified"] = json!(true);
    result["signer"] = json!(proof.trusted.fingerprint());
    result["ancestry_verified"] = json!(false);
    Ok(result)
}
/// Every record signed by its supplied key, oldest first, each naming the
/// previous revision as its parent. Omitted, newer or parallel records and
/// signing times cannot be detected from the supplied files.
pub fn verify_signed_history(records: &[(&Path, RevisionSignature)]) -> Result<Value, String> {
    if records.is_empty() || records.len() > MAX_SIGNED_HISTORY {
        return Err("select 1 to 32 signed revisions, oldest first".into());
    }
    let mut entries: Vec<Value> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (path, proof) in records {
        let record = read_signed_revision(path, proof)?;
        if !seen.insert(record["record_sha256"].to_string()) {
            return Err("signed revision selected more than once".into());
        }
        let info = inspect_record(&record)?;
        if let Some(previous) = entries.last() {
            if info["parent"] != previous["revision"] {
                return Err("signed revisions do not link in the supplied order".into());
            }
            if info["document_id"] != previous["document_id"] {
                return Err("signed revisions name different documents".into());
            }
        }
        entries.push(json!({"revision":info["revision"],"parent":info["parent"],
            "document_id":info["document_id"],"signer":proof.trusted.fingerprint()}));
    }
    Ok(
        json!({"version":1,"count":entries.len(),"entries":entries,"signatures_verified":true,
        "links_verified":true,"completeness_verified":false,"time_verified":false}),
    )
}
/// The identity travels inside the exact recorded source; the record format is unchanged.
fn record_document(record: &Value) -> Result<Option<String>, String> {
    let source = record["source"].as_str().ok_or("missing source")?;
    crate::identity::get(source.as_bytes()).map_err(|e| e.to_string())
}
/// Unknown unless both records carry an identity. A match is not proof of origin.
fn same_document(a: &Value, b: &Value) -> Result<Option<bool>, String> {
    Ok(record_document(a)?
        .zip(record_document(b)?)
        .map(|(x, y)| x == y))
}
fn inspect_record(record: &Value) -> Result<Value, String> {
    let source = record["source"].as_str().ok_or("missing source")?;
    let (_, crlf) = normalized(source.as_bytes())?;
    Ok(
        json!({"version":1,"document_id":record_document(record)?,"parent":record["parent"],"revision":record["revision"],
       "bytes":source.len(),"lines":source.lines().count(),"newline":if crlf{"CRLF"}else{"LF"}}),
    )
}
/// A linear-time summary of one changed line span, not a minimal diff.
/// Compare exact line slices, including terminators. No source text in response.
pub fn compare_revisions(left: &Path, right: &Path) -> Result<Value, String> {
    let a = read_revision(left)?;
    let b = read_revision(right)?;
    let x = a["source"].as_str().ok_or("missing source")?;
    let y = b["source"].as_str().ok_or("missing source")?;
    let xs: Vec<_> = x.split_inclusive('\n').collect();
    let ys: Vec<_> = y.split_inclusive('\n').collect();
    let prefix = xs.iter().zip(&ys).take_while(|(l, r)| l == r).count();
    let suffix = xs[prefix..]
        .iter()
        .rev()
        .zip(ys[prefix..].iter().rev())
        .take_while(|(l, r)| l == r)
        .count();
    Ok(
        json!({"version":1,"identical":x==y,"left_revision":a["revision"],
      "right_revision":b["revision"],"same_recorded_parent":a["parent"]==b["parent"],"same_document":same_document(&a,&b)?,
      "common_prefix_lines":prefix,"common_suffix_lines":suffix,
      "left_changed_lines":xs.len()-prefix-suffix,"right_changed_lines":ys.len()-prefix-suffix}),
    )
}
pub fn restore_revision(path: &Path, expected: &str, dest: &Path) -> Result<Value, String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmd") {
        return Err("choose a new absolute .gmd destination".into());
    }
    let record = read_revision(path)?;
    let source = record["source"].as_str().ok_or("missing source")?;
    if record["revision"].as_str() != Some(expected) {
        return Err("selected snapshot revision conflict".into());
    }
    publish(dest, source.as_bytes(), MAX_SOURCE, || Ok(()))?;
    Ok(json!({"version":1,"restored":true,"revision":expected}))
}

/// Explicit source-bearing comparison; no writes. Bound the quadratic work and
/// the number of native rows; large changes retain the exact summary only.
pub fn visual_diff(left: &Path, right: &Path) -> Result<Value, String> {
    diff_records(&read_revision(left)?, &read_revision(right)?)
}
fn diff_records(a: &Value, b: &Value) -> Result<Value, String> {
    let x = a["source"].as_str().ok_or("missing source")?;
    let y = b["source"].as_str().ok_or("missing source")?;
    let mut result = diff_texts(x, y);
    result["left_revision"] = a["revision"].clone();
    result["right_revision"] = b["revision"].clone();
    result["same_recorded_parent"] = json!(a["parent"] == b["parent"]);
    result["same_document"] = json!(same_document(a, b)?);
    Ok(result)
}
/// Exact line slices of two texts. Bounds the work; a large change keeps only its size.
pub(crate) fn diff_texts(x: &str, y: &str) -> Value {
    let xs: Vec<_> = x.split_inclusive('\n').collect();
    let ys: Vec<_> = y.split_inclusive('\n').collect();
    let prefix = xs.iter().zip(&ys).take_while(|(l, r)| l == r).count();
    let suffix = xs[prefix..]
        .iter()
        .rev()
        .zip(ys[prefix..].iter().rev())
        .take_while(|(l, r)| l == r)
        .count();
    let l = &xs[prefix..xs.len() - suffix];
    let r = &ys[prefix..ys.len() - suffix];
    let mut result = json!({"version":1,"identical":x==y,
      "common_prefix_lines":prefix,"common_suffix_lines":suffix,
      "left_changed_lines":l.len(),"right_changed_lines":r.len(),"rows":[],"detail":"complete"});
    if l.len() + r.len() > 512
        || l.iter().chain(r.iter()).map(|s| s.len()).sum::<usize>() > 128 * 1024
    {
        result["detail"] = json!("summary-only");
        return result;
    }
    // LCS over exact line slices (including terminators).
    let n = r.len() + 1;
    let mut dp = vec![0u16; (l.len() + 1) * n];
    for i in (0..l.len()).rev() {
        for j in (0..r.len()).rev() {
            dp[i * n + j] = if l[i] == r[j] {
                1 + dp[(i + 1) * n + j + 1]
            } else {
                dp[(i + 1) * n + j].max(dp[i * n + j + 1])
            };
        }
    }
    fn row(kind: &str, left: Option<usize>, right: Option<usize>, s: &str) -> Value {
        let (text, ending) = if let Some(t) = s.strip_suffix("\r\n") {
            (t, "CRLF")
        } else if let Some(t) = s.strip_suffix('\n') {
            (t, "LF")
        } else {
            (s, "none")
        };
        json!({"kind":kind,"left":left,"right":right,"text":text,"ending":ending})
    }
    let mut rows = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < l.len() || j < r.len() {
        if i < l.len() && j < r.len() && l[i] == r[j] {
            rows.push(row(
                "equal",
                Some(prefix + i + 1),
                Some(prefix + j + 1),
                l[i],
            ));
            i += 1;
            j += 1;
        } else if i < l.len() && (j == r.len() || dp[(i + 1) * n + j] >= dp[i * n + j + 1]) {
            rows.push(row("removed", Some(prefix + i + 1), None, l[i]));
            i += 1;
        } else {
            rows.push(row("added", None, Some(prefix + j + 1), r[j]));
            j += 1;
        }
    }
    result["rows"] = json!(rows);
    result
}

fn encrypted_revision_path(path: &Path) -> bool {
    path.is_absolute()
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".gmdrev.age"))
}
fn read_encrypted_revision(
    path: &Path,
    identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    if !encrypted_revision_path(path) {
        return Err("expected absolute .gmdrev.age record".into());
    }
    let envelope = read_limit(path, MAX_REVISION_RECORD + 64 * 1024)?;
    let record = crate::confidential::decrypt_payload(&envelope, identity, MAX_REVISION_RECORD)
        .map_err(|e| e.to_string())?;
    decode_revision(&record)
}
pub fn snapshot_revision_encrypted(
    original: &Path,
    expected: &str,
    draft: &[u8],
    dest: &Path,
    recipients: &[&str],
) -> Result<Value, String> {
    if !encrypted_revision_path(dest) {
        return Err("choose a new absolute .gmdrev.age path".into());
    }
    let encoded = zeroize::Zeroizing::new(prepare_gui(&read(original)?, expected, draft)?);
    let record = zeroize::Zeroizing::new(revision_record(expected, encoded.as_bytes())?);
    let envelope = crate::confidential::encrypt_payload(&record, recipients, MAX_REVISION_RECORD)
        .map_err(|e| e.to_string())?;
    publish(dest, &envelope, MAX_REVISION_RECORD + 64 * 1024, || {
        if editor::revision(&read(original)?) != expected {
            return Err("source revision conflict".into());
        }
        Ok(())
    })?;
    Ok(
        json!({"version":1,"saved":true,"encrypted":true,"parent":expected,"revision":editor::revision(encoded.as_bytes())}),
    )
}
pub fn inspect_revision_encrypted(
    path: &Path,
    identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    let record = read_encrypted_revision(path, identity)?;
    let mut info = inspect_record(&record)?;
    info["encrypted"] = json!(true);
    Ok(info)
}
pub fn diff_revisions_encrypted(
    left: &Path,
    left_identity: &crate::confidential::Identity,
    right: &Path,
    right_identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    let a = read_encrypted_revision(left, left_identity)?;
    let b = read_encrypted_revision(right, right_identity)?;
    let mut result = diff_records(&a, &b)?;
    result["encrypted"] = json!(true);
    Ok(result)
}
/// Deliberate plaintext export of an admitted encrypted historical revision.
/// No existing destination is ever replaced.
pub fn restore_revision_plaintext(
    path: &Path,
    identity: &crate::confidential::Identity,
    expected: &str,
    dest: &Path,
) -> Result<Value, String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmd") {
        return Err("choose a new absolute plaintext .gmd destination".into());
    }
    let record = read_encrypted_revision(path, identity)?;
    let source = record["source"].as_str().ok_or("missing source")?;
    if record["revision"].as_str() != Some(expected) {
        return Err("selected snapshot revision conflict".into());
    }
    publish(dest, source.as_bytes(), MAX_SOURCE, || Ok(()))?;
    Ok(json!({"version":1,"restored":true,"plaintext":true,"revision":expected}))
}

/// Guarded local replacement for an explicitly private directory and cooperating
/// writers. The directory advisory lock is NOT an OS compare-and-swap.
pub fn replace_local(
    original: &Path,
    expected: &str,
    candidate: &[u8],
    backup: &Path,
) -> Result<Value, String> {
    replace_local_inner(original, expected, candidate, backup, None)
}
fn replace_local_inner(
    original: &Path,
    expected: &str,
    candidate: &[u8],
    backup: &Path,
    receipt: Option<&Path>,
) -> Result<Value, String> {
    use std::os::unix::fs::MetadataExt;
    if !original.is_absolute()
        || original.extension().and_then(|v| v.to_str()) != Some("gmd")
        || backup.extension().and_then(|v| v.to_str()) != Some("gmd")
        || original == backup
        || fs::canonicalize(original).ok().as_deref() != Some(original)
    {
        return Err("require canonical absolute local .gmd source and new .gmd backup".into());
    }
    let parent = original.parent().ok_or("missing source directory")?;
    if backup.parent() != Some(parent) || backup.file_name().is_none() {
        return Err("backup must be a new file in the same private directory".into());
    }
    let directory = File::open(parent).map_err(|_| "cannot open private directory")?;
    let dm = directory
        .metadata()
        .map_err(|_| "cannot inspect private directory")?;
    if !dm.is_dir() || dm.mode() & 0o7777 != 0o700 {
        return Err("transaction requires mode-0700 private directory".into());
    }
    directory
        .try_lock()
        .map_err(|_| "directory transaction lock unavailable; no replacement")?;
    if let Some(r) = receipt {
        if r.parent() != Some(parent)
            || r.extension().and_then(|v| v.to_str()) != Some("gmdtxn")
            || fs::symlink_metadata(r).is_ok()
            || fs::symlink_metadata(backup).is_ok()
        {
            return Err("choose new same-directory receipt and backup".into());
        }
    }
    let initial = fs::symlink_metadata(original).map_err(|_| "cannot inspect source")?;
    if !initial.is_file()
        || initial.nlink() != 1
        || initial.mode() & 0o7777 != 0o600
        || initial.uid() != dm.uid()
    {
        return Err("require singly linked mode-0600 source owned by directory owner".into());
    }
    let original_bytes = read(original)?;
    let encoded = prepare_gui(&original_bytes, expected, candidate)?;
    if encoded.as_bytes() == original_bytes {
        return Err("unchanged draft; replacement not needed".into());
    }
    let same_source = || -> Result<(), String> {
        let m = fs::symlink_metadata(original).map_err(|_| "source revision conflict")?;
        if !m.is_file()
            || m.dev() != initial.dev()
            || m.ino() != initial.ino()
            || m.nlink() != 1
            || m.mode() != initial.mode()
            || m.uid() != initial.uid()
            || m.gid() != initial.gid()
            || m.mtime() != initial.mtime()
            || m.mtime_nsec() != initial.mtime_nsec()
            || m.ctime() != initial.ctime()
            || m.ctime_nsec() != initial.ctime_nsec()
            || read(original)? != original_bytes
        {
            return Err("source revision or metadata conflict".into());
        }
        Ok(())
    };
    // Persist candidate first, then exclusive exact backup; never roll back by
    // replacing an unknown current revision or removing a published backup.
    let mut stage = stage_bytes(parent, encoded.as_bytes(), MAX_SOURCE)?;
    #[cfg(test)]
    transaction_fault("after_stage")?;
    let staged = stage.0.as_ref().ok_or("missing stage")?;
    let sm = fs::symlink_metadata(staged).map_err(|_| "cannot inspect stage")?;
    if sm.uid() != initial.uid() || sm.gid() != initial.gid() || sm.mode() & 0o7777 != 0o600 {
        return Err("replacement ownership or mode would differ".into());
    }
    if let Some(r) = receipt {
        let bytes = receipt_bytes(
            receipt_name(original)?,
            receipt_name(backup)?,
            receipt_name(staged)?,
            expected,
            &editor::revision(encoded.as_bytes()),
        )?;
        publish(r, &bytes, MAX_RECEIPT, same_source)?;
        #[cfg(test)]
        transaction_fault("after_receipt")?;
    }
    publish(backup, &original_bytes, MAX_SOURCE, same_source)?;
    same_source()?;
    if read(backup)? != original_bytes {
        return Err("backup readback conflict; no replacement".into());
    }
    // Explicit test-only fault points, absent from production builds.
    #[cfg(test)]
    transaction_fault("before_replace")?;
    fs::rename(staged, original)
        .map_err(|_| "replacement failed; backup retained; inspect state")?;
    stage.0 = None;
    #[cfg(test)]
    transaction_fault("after_replace")?;
    directory
        .sync_all()
        .map_err(|_| "replacement durability uncertain; backup retained; inspect state")?;
    #[cfg(test)]
    transaction_fault("after_directory_sync")?;
    if read(original).ok().as_deref() != Some(encoded.as_bytes())
        || read(backup).ok().as_deref() != Some(original_bytes.as_slice())
    {
        return Err("replacement readback uncertain; backup retained; inspect state".into());
    }
    Ok(
        json!({"version":1,"saved":true,"previous_revision":expected,"revision":editor::revision(encoded.as_bytes()),"backup_verified":true,"receipt_published":receipt.is_some()}),
    )
}
#[cfg(test)]
thread_local! {static TRANSACTION_FAULT:std::cell::Cell<&'static str>=const{std::cell::Cell::new("")};}
#[cfg(test)]
thread_local! {static TRANSACTION_PAUSE:std::cell::Cell<&'static str>=const{std::cell::Cell::new("")};}
#[cfg(test)]
fn transaction_fault(point: &str) -> Result<(), String> {
    if TRANSACTION_PAUSE.with(|f| f.get() == point) {
        println!("GMD_TEST_PAUSED:{point}");
        std::io::stdout().flush().expect("flush pause");
        loop {
            std::thread::park();
        }
    }
    if TRANSACTION_FAULT.with(|f| f.get() == point) {
        Err("synthetic interruption; inspect source and backup".into())
    } else {
        Ok(())
    }
}
/// Compare explicitly selected local transaction files against independently known
/// old/new byte digests. No inference of provenance, transaction success or durability.
pub fn inspect_interrupted_save(
    source: &Path,
    before: &str,
    after: &str,
    backup: &Path,
    stage: Option<&Path>,
) -> Result<Value, String> {
    use std::os::unix::fs::MetadataExt;
    if !revision_valid(before) || !revision_valid(after) || before == after {
        return Err("require distinct known original and candidate revisions".into());
    }
    let parent = source.parent().ok_or("missing source directory")?;
    if !parent.is_absolute() || fs::canonicalize(parent).ok().as_deref() != Some(parent) {
        return Err("require canonical absolute private directory".into());
    }
    let valid_document = |p: &Path| {
        p.parent() == Some(parent)
            && p.extension().and_then(|v| v.to_str()) == Some("gmd")
            && p.file_name().is_some()
    };
    if !valid_document(source) || !valid_document(backup) || source == backup {
        return Err("choose distinct same-directory .gmd source and backup".into());
    }
    if let Some(p) = stage {
        let valid_name = p
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix(".goreemark-stage-"))
            .and_then(|s| s.split_once('-'))
            .is_some_and(|(a, b)| {
                !a.is_empty()
                    && !b.is_empty()
                    && a.bytes().all(|v| v.is_ascii_digit())
                    && b.bytes().all(|v| v.is_ascii_digit())
            });
        if p.parent() != Some(parent) || !valid_name {
            return Err("choose an explicit same-directory staging filename".into());
        }
    }
    let directory = File::open(parent).map_err(|_| "cannot open private directory")?;
    let dm = directory
        .metadata()
        .map_err(|_| "cannot inspect private directory")?;
    if !dm.is_dir() || dm.mode() & 0o7777 != 0o700 {
        return Err("inspection requires mode-0700 private directory".into());
    }
    directory
        .try_lock()
        .map_err(|_| "directory busy; no inspection")?;
    // All readers are bounded, and only private regular single-link files are
    // admitted. Trusted stable paths and cooperative writers remain required.
    let classify = |p: &Path| -> Result<Value, String> {
        let m = match fs::symlink_metadata(p) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(json!({"state":"missing"}))
            }
            Err(_) => return Err("cannot inspect selected file".into()),
        };
        if !m.is_file() || m.nlink() != 1 || m.mode() & 0o7777 != 0o600 || m.uid() != dm.uid() {
            return Err("selected file is not a private singly linked regular file".into());
        }
        let data = read(p)?;
        let revision = editor::revision(&data);
        let state = if revision == before {
            "original"
        } else if revision == after {
            "candidate"
        } else {
            "other"
        };
        Ok(json!({"state":state,"revision":revision,"bytes":data.len()}))
    };
    let src = classify(source)?;
    let bak = classify(backup)?;
    let residue = match stage {
        Some(p) => classify(p)?,
        None => json!({"state":"not-selected"}),
    };
    let pattern = match (
        src["state"].as_str(),
        bak["state"].as_str(),
        residue["state"].as_str(),
    ) {
        (Some("original"), Some("missing"), Some("candidate")) => {
            "original-with-selected-candidate"
        }
        (Some("original"), Some("original"), Some("candidate")) => {
            "original-and-backup-with-selected-candidate"
        }
        (Some("candidate"), Some("original"), Some("missing" | "not-selected")) => {
            "candidate-and-original-backup"
        }
        _ => "unresolved",
    };
    Ok(
        json!({"version":1,"pattern":pattern,"source":src,"backup":bak,"stage":residue,
        "durability_verified":false,"provenance_verified":false}),
    )
}

const MAX_RECEIPT: usize = 4096;
fn receipt_bytes(
    source: &str,
    backup: &str,
    stage: &str,
    before: &str,
    after: &str,
) -> Result<Vec<u8>, String> {
    let name = |s: &str| {
        !s.is_empty()
            && s.len() <= 255
            && !s.contains(['/', '\\'])
            && !s.chars().any(char::is_control)
    };
    let valid_stage = stage
        .strip_prefix(".goreemark-stage-")
        .and_then(|s| s.split_once('-'))
        .is_some_and(|(a, b)| {
            !a.is_empty()
                && !b.is_empty()
                && a.bytes().all(|v| v.is_ascii_digit())
                && b.bytes().all(|v| v.is_ascii_digit())
        });
    if !name(source)
        || !name(backup)
        || !name(stage)
        || !source.ends_with(".gmd")
        || !backup.ends_with(".gmd")
        || source == backup
        || !valid_stage
        || !revision_valid(before)
        || !revision_valid(after)
        || before == after
    {
        return Err("invalid transaction receipt fields".into());
    }
    let mut record = json!({"version":1,"kind":"goreemark-save-intent","source":source,"backup":backup,"stage":stage,"before":before,"after":after});
    let raw = serde_json::to_vec(&record).map_err(|_| "receipt encoding failed")?;
    record["record_sha256"] = json!(editor::revision(&raw));
    let bytes = serde_json::to_vec(&record).map_err(|_| "receipt encoding failed")?;
    if bytes.len() > MAX_RECEIPT {
        return Err("receipt too large".into());
    }
    Ok(bytes)
}
fn receipt_name(path: &Path) -> Result<&str, String> {
    path.file_name()
        .and_then(|s| s.to_str())
        .ok_or("receipt requires UTF-8 filename".into())
}
/// Inspect only an explicit private receipt. It is an intent, not a commit record.
pub fn read_transaction_receipt(path: &Path) -> Result<Value, String> {
    use std::os::unix::fs::MetadataExt;
    let parent = path.parent().ok_or("missing receipt directory")?;
    if !parent.is_absolute()
        || fs::canonicalize(parent).ok().as_deref() != Some(parent)
        || path.extension().and_then(|s| s.to_str()) != Some("gmdtxn")
    {
        return Err("require canonical absolute .gmdtxn path".into());
    }
    let directory = File::open(parent).map_err(|_| "cannot open receipt directory")?;
    let dm = directory
        .metadata()
        .map_err(|_| "cannot inspect receipt directory")?;
    if !dm.is_dir() || dm.mode() & 0o7777 != 0o700 {
        return Err("require private receipt directory".into());
    }
    directory
        .try_lock()
        .map_err(|_| "directory busy; no receipt read")?;
    let value = receipt_locked(path, dm.uid())?;
    Ok(
        json!({"version":1,"intent":value,"completion_verified":false,"provenance_verified":false,"durability_verified":false}),
    )
}
fn private_bytes(path: &Path, owner: u32, limit: usize) -> Result<Vec<u8>, String> {
    use std::os::unix::fs::MetadataExt;
    let m = fs::symlink_metadata(path).map_err(|_| "cannot inspect selected private file")?;
    if !m.is_file() || m.nlink() != 1 || m.mode() & 0o7777 != 0o600 || m.uid() != owner {
        return Err("require private singly linked regular file".into());
    }
    read_limit(path, limit)
}
fn receipt_locked(path: &Path, owner: u32) -> Result<Value, String> {
    let raw = private_bytes(path, owner, MAX_RECEIPT)?;
    let value: Value = serde_json::from_slice(&raw).map_err(|_| "invalid receipt")?;
    let field = |k: &str| value[k].as_str().ok_or("invalid receipt field");
    if receipt_bytes(
        field("source")?,
        field("backup")?,
        field("stage")?,
        field("before")?,
        field("after")?,
    )? != raw
    {
        return Err("noncanonical or inconsistent receipt".into());
    }
    Ok(value)
}
/// Export an explicitly selected candidate from an interrupted save. Neither
/// the receipt nor matching digests confer authority to replace a document.
pub fn recover_stage_copy(
    receipt: &Path,
    expected_receipt: &str,
    basis: &Path,
    stage: &Path,
    dest: &Path,
) -> Result<Value, String> {
    use std::os::unix::fs::MetadataExt;
    let parent = receipt.parent().ok_or("missing receipt directory")?;
    if !parent.is_absolute()
        || fs::canonicalize(parent).ok().as_deref() != Some(parent)
        || receipt.extension().and_then(|x| x.to_str()) != Some("gmdtxn")
        || [basis, stage, dest]
            .iter()
            .any(|p| p.parent() != Some(parent))
        || dest.extension().and_then(|x| x.to_str()) != Some("gmd")
        || !revision_valid(expected_receipt)
    {
        return Err("require explicit same-directory private receipt, basis, stage and new .gmd destination".into());
    }
    let dir = File::open(parent).map_err(|_| "cannot open private directory")?;
    let dm = dir
        .metadata()
        .map_err(|_| "cannot inspect private directory")?;
    if !dm.is_dir() || dm.mode() & 0o7777 != 0o700 {
        return Err("require mode-0700 private directory".into());
    }
    dir.try_lock().map_err(|_| "directory busy; no recovery")?;
    let intent = receipt_locked(receipt, dm.uid())?;
    if intent["record_sha256"].as_str() != Some(expected_receipt)
        || intent["stage"].as_str() != Some(receipt_name(stage)?)
        || (intent["source"].as_str() != Some(receipt_name(basis)?)
            && intent["backup"].as_str() != Some(receipt_name(basis)?))
        || [&intent["source"], &intent["backup"]]
            .iter()
            .any(|v| v.as_str() == dest.file_name().and_then(|n| n.to_str()))
    {
        return Err("receipt selection or destination conflict".into());
    }
    let before = intent["before"]
        .as_str()
        .ok_or("missing original revision")?;
    let after = intent["after"]
        .as_str()
        .ok_or("missing candidate revision")?;
    let original = private_bytes(basis, dm.uid(), MAX_SOURCE)?;
    let candidate = private_bytes(stage, dm.uid(), MAX_SOURCE)?;
    if editor::revision(&original) != before || editor::revision(&candidate) != after {
        return Err("selected basis or stage revision conflict".into());
    }
    let (lf, _) = normalized(&candidate)?;
    if prepare_gui(&original, before, lf.as_bytes())?.as_bytes() != candidate {
        return Err(
            "candidate does not preserve original document profile and newline convention".into(),
        );
    }
    publish(dest, &candidate, MAX_SOURCE, || {
        if receipt_locked(receipt, dm.uid())? != intent
            || private_bytes(basis, dm.uid(), MAX_SOURCE)? != original
            || private_bytes(stage, dm.uid(), MAX_SOURCE)? != candidate
        {
            return Err("receipt or selected input changed; no publication".into());
        }
        Ok(())
    })?;
    Ok(
        json!({"version":1,"recovered":true,"revision":after,"receipt_record_sha256":expected_receipt,"provenance_verified":false,"transaction_completion_verified":false}),
    )
}
pub fn replace_local_with_receipt(
    original: &Path,
    expected: &str,
    candidate: &[u8],
    backup: &Path,
    receipt: &Path,
) -> Result<Value, String> {
    replace_local_inner(original, expected, candidate, backup, Some(receipt))
}

const MAX_CATALOG: usize = 32 * 1024;
const MAX_CATALOG_ENTRIES: usize = 32;
fn catalog_filename(name: &str, encrypted: bool) -> bool {
    name.len() <= 255
        && name.ends_with(if encrypted { ".gmdrev.age" } else { ".gmdrev" })
        && !name.contains(['/', '\\'])
        && !name.chars().any(char::is_control)
}
fn catalog_directory(path: &Path, encrypted: bool) -> Result<(File, u32), String> {
    use std::os::unix::fs::MetadataExt;
    let parent = path.parent().ok_or("missing catalog directory")?;
    if !parent.is_absolute()
        || fs::canonicalize(parent).ok().as_deref() != Some(parent)
        || !path
            .file_name()
            .and_then(|v| v.to_str())
            .is_some_and(|n| n.ends_with(if encrypted { ".gmdcat.age" } else { ".gmdcat" }))
    {
        return Err("require canonical absolute catalog path of selected type".into());
    }
    let directory = File::open(parent).map_err(|_| "cannot open catalog directory")?;
    let m = directory
        .metadata()
        .map_err(|_| "cannot inspect catalog directory")?;
    if !m.is_dir() || m.mode() & 0o7777 != 0o700 {
        return Err("catalog requires private mode-0700 directory".into());
    }
    directory.try_lock().map_err(|_| "catalog directory busy")?;
    Ok((directory, m.uid()))
}
fn catalog_entry(path: &Path, owner: u32) -> Result<Value, String> {
    let name = receipt_name(path)?;
    if !catalog_filename(name, false) {
        return Err("catalog accepts explicitly selected plaintext .gmdrev records only".into());
    }
    let raw = private_bytes(path, owner, MAX_REVISION_RECORD)?;
    let record = decode_revision(&raw)?;
    let info = inspect_record(&record)?;
    Ok(
        json!({"name":name,"file_sha256":editor::revision(&raw),"parent":info["parent"],
        "revision":info["revision"],"bytes":info["bytes"],"lines":info["lines"],"newline":info["newline"]}),
    )
}
fn catalog_bytes(entries: &[Value], encrypted: bool) -> Result<Vec<u8>, String> {
    if entries.is_empty() || entries.len() > MAX_CATALOG_ENTRIES {
        return Err("catalog requires 1 to 32 entries".into());
    }
    let mut last: Option<&str> = None;
    for entry in entries {
        let name = entry["name"].as_str().ok_or("missing catalog filename")?;
        if !catalog_filename(name, encrypted)
            || last.is_some_and(|p| p >= name)
            || !["file_sha256", "parent", "revision"]
                .iter()
                .all(|k| entry[*k].as_str().is_some_and(revision_valid))
            || !entry["bytes"]
                .as_u64()
                .is_some_and(|n| n > 0 && n <= MAX_SOURCE as u64)
            || !entry["lines"]
                .as_u64()
                .is_some_and(|n| n > 0 && n <= MAX_SOURCE as u64)
            || !matches!(entry["newline"].as_str(), Some("LF" | "CRLF"))
            || entry.as_object().is_none_or(|o| o.len() != 7)
        {
            return Err("invalid, duplicate or unsorted catalog entry".into());
        }
        last = Some(name);
    }
    let kind = if encrypted {
        "goreemark-encrypted-revision-catalog"
    } else {
        "goreemark-revision-catalog"
    };
    let mut value = json!({"version":1,"kind":kind,"entries":entries});
    let raw =
        zeroize::Zeroizing::new(serde_json::to_vec(&value).map_err(|_| "catalog encoding failed")?);
    value["catalog_sha256"] = json!(editor::revision(&raw));
    let raw = serde_json::to_vec(&value).map_err(|_| "catalog encoding failed")?;
    if raw.len() > MAX_CATALOG {
        return Err("catalog exceeds byte limit".into());
    }
    Ok(raw)
}
fn catalog_read(path: &Path, owner: u32) -> Result<Value, String> {
    let raw = private_bytes(path, owner, MAX_CATALOG)?;
    decode_catalog(&raw, false)
}
fn decode_catalog(raw: &[u8], encrypted: bool) -> Result<Value, String> {
    let value: Value = serde_json::from_slice(raw).map_err(|_| "invalid catalog")?;
    let entries = value["entries"]
        .as_array()
        .ok_or("missing catalog entries")?;
    if zeroize::Zeroizing::new(catalog_bytes(entries, encrypted)?).as_slice() != raw {
        return Err("catalog integrity or canonical framing mismatch".into());
    }
    Ok(value)
}
pub fn create_revision_catalog(dest: &Path, records: &[&Path]) -> Result<Value, String> {
    let (_directory, owner) = catalog_directory(dest, false)?;
    if records.is_empty() || records.len() > MAX_CATALOG_ENTRIES {
        return Err("select 1 to 32 revision records".into());
    }
    let parent = dest.parent().ok_or("missing catalog directory")?;
    let mut entries = Vec::new();
    for record in records {
        if record.parent() != Some(parent) {
            return Err("select same-directory records".into());
        }
        entries.push(catalog_entry(record, owner)?);
    }
    entries.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let raw = catalog_bytes(&entries, false)?;
    publish(dest, &raw, MAX_CATALOG, || {
        for entry in &entries {
            let file = parent.join(entry["name"].as_str().ok_or("missing catalog filename")?);
            let bytes = private_bytes(&file, owner, MAX_REVISION_RECORD)?;
            if entry["file_sha256"].as_str() != Some(&editor::revision(&bytes)) {
                return Err("selected record changed before catalog publication".into());
            }
        }
        Ok(())
    })?;
    let catalog = catalog_read(dest, owner)?;
    Ok(json!({"version":1,"saved":true,"catalog":catalog,"ancestry_verified":false}))
}
/// Metadata only; does not open any recorded revision.
pub fn inspect_revision_catalog(path: &Path) -> Result<Value, String> {
    let (_directory, owner) = catalog_directory(path, false)?;
    Ok(
        json!({"version":1,"catalog":catalog_read(path,owner)?,"records_verified":false,"ancestry_verified":false}),
    )
}
/// Explicitly verify all listed records against the inspected catalog digest.
pub fn verify_revision_catalog(path: &Path, expected: &str) -> Result<Value, String> {
    let (_directory, owner) = catalog_directory(path, false)?;
    let catalog = catalog_read(path, owner)?;
    if catalog["catalog_sha256"].as_str() != Some(expected) {
        return Err("catalog selection conflict".into());
    }
    let parent = path.parent().ok_or("missing catalog directory")?;
    let entries = catalog["entries"]
        .as_array()
        .ok_or("missing catalog entries")?;
    for entry in entries {
        let file = parent.join(entry["name"].as_str().ok_or("missing catalog filename")?);
        if catalog_entry(&file, owner)? != *entry {
            return Err("catalog record mismatch".into());
        }
    }
    if catalog_read(path, owner)? != catalog {
        return Err("catalog changed during verification".into());
    }
    Ok(
        json!({"version":1,"catalog_sha256":expected,"records_verified":true,"count":entries.len(),"ancestry_verified":false}),
    )
}

/// "same" only when the record still matches its entry in every field.
fn catalog_state(
    file: &Path,
    entry: &Value,
    current: impl FnOnce(&Path) -> Result<Value, String>,
) -> &'static str {
    if let Err(e) = fs::symlink_metadata(file) {
        if e.kind() == std::io::ErrorKind::NotFound {
            return "missing";
        }
    }
    match current(file) {
        Ok(now) if now == *entry => "same",
        Ok(_) => "changed",
        // Damaged, replaced by something else, not private, or not opened by this key.
        Err(_) => "unreadable",
    }
}
fn catalog_states_reply(
    path: &Path,
    expected: &str,
    encrypted: bool,
    read: impl Fn() -> Result<Value, String>,
    current: impl Fn(&Path) -> Result<Value, String>,
) -> Result<Value, String> {
    let catalog = read()?;
    if catalog["catalog_sha256"].as_str() != Some(expected) {
        return Err("catalog selection conflict".into());
    }
    let parent = path.parent().ok_or("missing catalog directory")?;
    let mut states = Vec::new();
    for entry in catalog["entries"]
        .as_array()
        .ok_or("missing catalog entries")?
    {
        let name = entry["name"].as_str().ok_or("missing catalog filename")?;
        states
            .push(json!({"name":name,"state":catalog_state(&parent.join(name), entry, &current)}));
    }
    if read()? != catalog {
        return Err("catalog changed during verification".into());
    }
    let verified = states.iter().all(|s| s["state"] == "same");
    Ok(
        json!({"version":1,"encrypted":encrypted,"catalog_sha256":expected,"records_verified":verified,"states":states,"ancestry_verified":false}),
    )
}
/// Like `verify_revision_catalog`, but says which listed records differ instead of refusing them all.
pub fn revision_catalog_states(path: &Path, expected: &str) -> Result<Value, String> {
    let (_directory, owner) = catalog_directory(path, false)?;
    catalog_states_reply(
        path,
        expected,
        false,
        || catalog_read(path, owner),
        |file| catalog_entry(file, owner),
    )
}
pub fn encrypted_catalog_states(
    path: &Path,
    expected: &str,
    catalog_identity: &crate::confidential::Identity,
    record_identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    let (_directory, owner) = catalog_directory(path, true)?;
    catalog_states_reply(
        path,
        expected,
        true,
        || encrypted_catalog_read(path, owner, catalog_identity),
        |file| encrypted_catalog_entry(file, owner, record_identity),
    )
}

const MAX_ENCRYPTED_CATALOG: usize = MAX_CATALOG + 64 * 1024;
const MAX_ENCRYPTED_RECORD: usize = MAX_REVISION_RECORD + 64 * 1024;
fn encrypted_catalog_entry(
    path: &Path,
    owner: u32,
    identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    let name = receipt_name(path)?;
    if !catalog_filename(name, true) {
        return Err("select encrypted .gmdrev.age records only".into());
    }
    let raw = private_bytes(path, owner, MAX_ENCRYPTED_RECORD)?;
    let decrypted = crate::confidential::decrypt_payload(&raw, identity, MAX_REVISION_RECORD)
        .map_err(|e| e.to_string())?;
    let record = decode_revision(&decrypted)?;
    let info = inspect_record(&record)?;
    Ok(
        json!({"name":name,"file_sha256":editor::revision(&raw),"parent":info["parent"],
        "revision":info["revision"],"bytes":info["bytes"],"lines":info["lines"],"newline":info["newline"]}),
    )
}
fn encrypted_catalog_read(
    path: &Path,
    owner: u32,
    identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    let raw = private_bytes(path, owner, MAX_ENCRYPTED_CATALOG)?;
    let decrypted = crate::confidential::decrypt_payload(&raw, identity, MAX_CATALOG)
        .map_err(|e| e.to_string())?;
    decode_catalog(&decrypted, true)
}
/// Encrypt a canonical manifest of encrypted revision records; never stage plaintext.
pub fn create_encrypted_catalog(
    dest: &Path,
    records: &[&Path],
    record_identity: &crate::confidential::Identity,
    recipient: &str,
) -> Result<Value, String> {
    let (_directory, owner) = catalog_directory(dest, true)?;
    if records.is_empty() || records.len() > MAX_CATALOG_ENTRIES {
        return Err("select 1 to 32 encrypted records".into());
    }
    let parent = dest.parent().ok_or("missing catalog directory")?;
    let mut entries = Vec::new();
    for record in records {
        if record.parent() != Some(parent) {
            return Err("select same-directory encrypted records".into());
        }
        entries.push(encrypted_catalog_entry(record, owner, record_identity)?);
    }
    entries.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let raw = zeroize::Zeroizing::new(catalog_bytes(&entries, true)?);
    let envelope = crate::confidential::encrypt_payload(&raw, &[recipient], MAX_CATALOG)
        .map_err(|e| e.to_string())?;
    publish(dest, &envelope, MAX_ENCRYPTED_CATALOG, || {
        for entry in &entries {
            let file = parent.join(entry["name"].as_str().ok_or("missing catalog filename")?);
            let bytes = private_bytes(&file, owner, MAX_ENCRYPTED_RECORD)?;
            if entry["file_sha256"].as_str() != Some(&editor::revision(&bytes)) {
                return Err("selected encrypted record changed before publication".into());
            }
        }
        Ok(())
    })?;
    Ok(json!({"version":1,"saved":true,"encrypted":true,"ancestry_verified":false}))
}
pub fn inspect_encrypted_catalog(
    path: &Path,
    identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    let (_directory, owner) = catalog_directory(path, true)?;
    Ok(
        json!({"version":1,"encrypted":true,"catalog":encrypted_catalog_read(path,owner,identity)?,"records_verified":false,"ancestry_verified":false}),
    )
}
pub fn verify_encrypted_catalog(
    path: &Path,
    expected: &str,
    catalog_identity: &crate::confidential::Identity,
    record_identity: &crate::confidential::Identity,
) -> Result<Value, String> {
    let (_directory, owner) = catalog_directory(path, true)?;
    let catalog = encrypted_catalog_read(path, owner, catalog_identity)?;
    if catalog["catalog_sha256"].as_str() != Some(expected) {
        return Err("catalog selection conflict".into());
    }
    let parent = path.parent().ok_or("missing catalog directory")?;
    let entries = catalog["entries"]
        .as_array()
        .ok_or("missing catalog entries")?;
    for entry in entries {
        let file = parent.join(entry["name"].as_str().ok_or("missing catalog filename")?);
        if encrypted_catalog_entry(&file, owner, record_identity)? != *entry {
            return Err("encrypted catalog record mismatch".into());
        }
    }
    if encrypted_catalog_read(path, owner, catalog_identity)? != catalog {
        return Err("catalog changed during verification".into());
    }
    Ok(
        json!({"version":1,"encrypted":true,"catalog_sha256":expected,"records_verified":true,"count":entries.len(),"ancestry_verified":false}),
    )
}

// A helper process that a test starts inherits the folders other tests have open until it runs, and
// their locks with them. Tests that start helpers or lock folders therefore take turns.
#[cfg(test)]
pub(crate) fn test_turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
#[cfg(test)]
mod transaction_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn interruptions_preserve_backup_and_known_bytes() {
        let _turn = test_turn();
        for point in ["before_replace", "after_replace"] {
            let dir = std::env::temp_dir().join(format!(
                "gmd-transaction-test-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            let fixture = Fixture(dir);
            fs::set_permissions(&fixture.0, fs::Permissions::from_mode(0o700)).unwrap();
            let original = fixture.0.join("source.gmd");
            let backup = fixture.0.join("backup.gmd");
            let before = b"<!-- goreemark:0.1 -->\n# Original\n";
            let after = b"<!-- goreemark:0.1 -->\n# Updated\n";
            fs::write(&original, before).unwrap();
            fs::set_permissions(&original, fs::Permissions::from_mode(0o600)).unwrap();
            TRANSACTION_FAULT.with(|f| f.set(point));
            let result = replace_local(&original, &editor::revision(before), after, &backup);
            TRANSACTION_FAULT.with(|f| f.set(""));
            assert!(result.is_err());
            assert_eq!(fs::read(backup).unwrap(), before);
            assert_eq!(
                fs::read(original).unwrap(),
                if point == "before_replace" {
                    before.as_slice()
                } else {
                    after.as_slice()
                }
            );
        }
    }
    // Run the same test executable as an isolated child, stop at exact
    // persistence boundaries, and terminate only that owned child.
    #[test]
    fn process_termination_preserves_known_state() {
        let _turn = test_turn();
        use std::io::{BufRead, BufReader};
        use std::os::unix::process::ExitStatusExt;
        use std::process::{Command, Stdio};
        use std::time::Duration;
        const POINTS: [&str; 5] = [
            "after_stage",
            "after_receipt",
            "before_replace",
            "after_replace",
            "after_directory_sync",
        ];
        const BEFORE: &[u8] = b"<!-- goreemark:0.1 -->\n# Original\n";
        const AFTER: &[u8] = b"<!-- goreemark:0.1 -->\n# Updated\n";
        if let Some(point) = std::env::var_os("GMD_TEST_INTERRUPT_POINT") {
            let point = POINTS
                .into_iter()
                .find(|p| point == *p)
                .expect("valid test point");
            let dir =
                std::path::PathBuf::from(std::env::var_os("GMD_TEST_FIXTURE").expect("fixture"));
            let source = dir.join("source.gmd");
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&source)
                .unwrap();
            f.write_all(BEFORE).unwrap();
            f.sync_all().unwrap();
            drop(f);
            TRANSACTION_PAUSE.with(|v| v.set(point));
            let result = replace_local_with_receipt(
                &source,
                &editor::revision(BEFORE),
                AFTER,
                &dir.join("backup.gmd"),
                &dir.join("intent.gmdtxn"),
            );
            panic!("child unexpectedly completed: {result:?}");
        }
        for point in POINTS {
            let dir = std::env::temp_dir().join(format!(
                "gmd-kill-test-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            let fixture = Fixture(dir);
            fs::set_permissions(&fixture.0, fs::Permissions::from_mode(0o700)).unwrap();
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "editor_io::transaction_tests::process_termination_preserves_known_state",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env("GMD_TEST_INTERRUPT_POINT", point)
                .env("GMD_TEST_FIXTURE", &fixture.0)
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let stdout = child.stdout.take().unwrap();
            let (tx, rx) = std::sync::mpsc::channel();
            let marker = format!("GMD_TEST_PAUSED:{point}");
            let reader = std::thread::spawn(move || {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    if line.contains(&marker) {
                        let _ = tx.send(());
                        break;
                    }
                }
            });
            let reached = rx.recv_timeout(Duration::from_secs(15));
            let _ = child.kill();
            let status = child.wait().unwrap();
            reader.join().unwrap();
            assert!(reached.is_ok(), "child did not reach {point}");
            assert_eq!(status.signal(), Some(9));
            let source = fixture.0.join("source.gmd");
            let backup = fixture.0.join("backup.gmd");
            let committed = matches!(point, "after_replace" | "after_directory_sync");
            assert_eq!(
                fs::read(&source).unwrap(),
                if committed { AFTER } else { BEFORE }
            );
            if matches!(point, "after_stage" | "after_receipt") {
                assert!(!backup.exists());
            } else {
                assert_eq!(fs::read(&backup).unwrap(), BEFORE);
            }
            let staged = fs::read_dir(&fixture.0)
                .unwrap()
                .filter_map(Result::ok)
                .find(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .starts_with(".goreemark-stage-")
                })
                .map(|e| e.path());
            let inspection = inspect_interrupted_save(
                &source,
                &editor::revision(BEFORE),
                &editor::revision(AFTER),
                &backup,
                staged.as_deref(),
            )
            .unwrap();
            assert_eq!(
                inspection["pattern"],
                match point {
                    "after_stage" | "after_receipt" => "original-with-selected-candidate",
                    "before_replace" => "original-and-backup-with-selected-candidate",
                    _ => "candidate-and-original-backup",
                }
            );
            assert_eq!(inspection["durability_verified"], false);
            assert_eq!(inspection["provenance_verified"], false);
            let receipt = fixture.0.join("intent.gmdtxn");
            if point == "after_stage" {
                assert!(!receipt.exists());
            } else {
                let info = read_transaction_receipt(&receipt).unwrap();
                assert_eq!(info["intent"]["before"], editor::revision(BEFORE));
                assert_eq!(info["intent"]["after"], editor::revision(AFTER));
                assert_eq!(info["completion_verified"], false);
            }
            if matches!(point, "after_receipt" | "before_replace") {
                let intent = read_transaction_receipt(&receipt).unwrap();
                let record = intent["intent"]["record_sha256"].as_str().unwrap();
                let copy = fixture.0.join("recovered.gmd");
                recover_stage_copy(&receipt, record, &source, staged.as_deref().unwrap(), &copy)
                    .unwrap();
                assert_eq!(fs::read(&copy).unwrap(), AFTER);
                assert_eq!(fs::read(&source).unwrap(), BEFORE);
                assert_eq!(fs::read(staged.as_ref().unwrap()).unwrap(), AFTER);
            }
            let directory = File::open(&fixture.0).unwrap();
            directory
                .try_lock()
                .expect("dead writer released directory lock");
            drop(directory);
            // Explicit new transaction; do not delete unknown stage files or
            // overwrite an existing backup to recover.
            let current = if committed { AFTER } else { BEFORE };
            let next = if committed { BEFORE } else { AFTER };
            let next_backup = fixture.0.join("retry-backup.gmd");
            replace_local(&source, &editor::revision(current), next, &next_backup).unwrap();
            assert_eq!(fs::read(&next_backup).unwrap(), current);
            assert_eq!(fs::read(&source).unwrap(), next);
            if !matches!(point, "after_stage" | "after_receipt") {
                assert_eq!(fs::read(&backup).unwrap(), BEFORE);
            }
            let residue = fs::read_dir(&fixture.0)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .starts_with(".goreemark-stage-")
                })
                .collect::<Vec<_>>();
            assert_eq!(residue.len(), if committed { 0 } else { 1 });
            for e in residue {
                assert_eq!(fs::read(e.path()).unwrap(), AFTER);
            }
            println!("Verified real process termination at {point}; explicit subsequent transaction passed");
        }
    }
}
