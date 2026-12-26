//! Ordinary Save for one local file. Linux only.
//!
//! The new text is written completely beside the file. Then both change places in
//! one step, so the file always holds one whole text. What comes out of that step is
//! the text that was really there: if another program was faster, the step is undone
//! and the caller is told. The text from before each save can be kept in a private
//! folder, and a save that was stopped is picked up from there.
use crate::{
    editor,
    editor_io::{self, diff_texts, gui_text, model, normalized, prepare_gui, publish},
    MAX_SOURCE,
};
use rustix::{
    fs::{self as sys, OFlags, RenameFlags},
    io::Errno,
};
use serde_json::{json, Value};
use std::{
    fs::{self, DirBuilder, File, Metadata, OpenOptions, Permissions},
    io::{self, ErrorKind, Read, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    },
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// How many earlier texts stay for one document.
pub const KEPT: usize = 10;
const JOURNAL: &str = "unfinished.json";
const MAX_JOURNAL: usize = 32 * 1024;
const LOCK_WAIT: Duration = Duration::from_secs(2);

/// Why nothing was saved. The file is as it was.
enum Stop {
    /// The file no longer holds the text that this save would replace.
    Changed,
    /// A fixed word that the host turns into a sentence.
    Failed(&'static str),
    /// The request or the draft itself was refused.
    Refused(String),
}
impl From<String> for Stop {
    fn from(s: String) -> Self {
        Self::Refused(s)
    }
}
impl From<io::Error> for Stop {
    fn from(e: io::Error) -> Self {
        Self::Failed(match e.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => "full",
            ErrorKind::PermissionDenied => "denied",
            ErrorKind::ReadOnlyFilesystem => "read-only",
            ErrorKind::NotFound => "missing",
            _ => "failed",
        })
    }
}
impl From<Errno> for Stop {
    fn from(e: Errno) -> Self {
        io::Error::from(e).into()
    }
}
type Saved<T> = Result<T, Stop>;

/// The text that the person started from. Its digest is the authority, not the file.
pub struct Base<'a> {
    pub revision: &'a str,
    pub crlf: bool,
    pub text: &'a [u8],
}
impl Base<'_> {
    fn bytes(&self) -> Result<Vec<u8>, String> {
        gui_text(self.text)?;
        let text = std::str::from_utf8(self.text).map_err(|_| "invalid UTF-8")?;
        let bytes = if self.crlf {
            text.replace('\n', "\r\n")
        } else {
            text.to_owned()
        }
        .into_bytes();
        if bytes.len() > MAX_SOURCE || editor::revision(&bytes) != self.revision {
            return Err("source revision conflict".into());
        }
        Ok(bytes)
    }
}
/// Validate a draft against the text it started from. Reads no file.
pub fn check(base: &Base, draft: &[u8]) -> Result<Value, String> {
    let text = prepare_gui(&base.bytes()?, base.revision, draft)?;
    Ok(json!({"version":1,"document":model(text.as_bytes())?}))
}

fn millis(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(0))
}
fn random_name(prefix: &str) -> Saved<String> {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).map_err(|_| Stop::Failed("failed"))?;
    Ok(b.iter()
        .fold(prefix.to_owned(), |s, x| s + &format!("{x:02x}")))
}
fn open_regular(path: &Path) -> io::Result<File> {
    let flags = (OFlags::NOFOLLOW | OFlags::NONBLOCK).bits();
    OpenOptions::new()
        .read(true)
        .custom_flags(i32::try_from(flags).map_err(|_| ErrorKind::InvalidInput)?)
        .open(path)
}
fn bounded(file: &mut File) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take((MAX_SOURCE + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_SOURCE {
        return Err(ErrorKind::FileTooLarge.into());
    }
    Ok(bytes)
}
/// The document's folder without links in its path, and the document in it.
fn place(path: &Path) -> Saved<(PathBuf, PathBuf)> {
    let name = path
        .file_name()
        .ok_or_else(|| Stop::Refused("missing file name".into()))?;
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gmd"))
    {
        return Err(Stop::Refused("require an absolute .gmd path".into()));
    }
    let folder = fs::canonicalize(path.parent().ok_or(Stop::Failed("missing"))?)?;
    let file = folder.join(name);
    Ok((folder, file))
}
/// What is in the file now, and whether its owner, name and rights can be kept.
struct Now {
    file: File,
    meta: Metadata,
    bytes: Vec<u8>,
    revision: String,
}
impl Now {
    fn modified(&self) -> u64 {
        self.meta.modified().map_or(0, millis)
    }
}
fn look(file: &Path) -> Saved<Now> {
    let m = fs::symlink_metadata(file)?;
    if m.is_symlink() {
        return Err(Stop::Failed("link"));
    }
    if !m.is_file() {
        return Err(Stop::Failed("special"));
    }
    let mut handle = open_regular(file)?;
    let meta = handle.metadata()?;
    if !meta.is_file() || meta.len() > MAX_SOURCE as u64 {
        return Err(Stop::Failed("special"));
    }
    let bytes = bounded(&mut handle)?;
    Ok(Now {
        revision: editor::revision(&bytes),
        file: handle,
        meta,
        bytes,
    })
}
fn replaceable(folder: &Path, now: &Now) -> Saved<()> {
    let m = &now.meta;
    if m.nlink() != 1 {
        return Err(Stop::Failed("names"));
    }
    if m.uid() != rustix::process::geteuid().as_raw() {
        return Err(Stop::Failed("owner"));
    }
    if m.mode() & 0o7000 != 0 {
        return Err(Stop::Failed("special"));
    }
    if m.mode() & 0o200 == 0 {
        return Err(Stop::Failed("read-only"));
    }
    sys::access(folder, sys::Access::WRITE_OK | sys::Access::EXEC_OK)?;
    Ok(())
}
/// Rights, group and extended attributes of the file, on the new file. Never fewer or more.
fn keep_rights(now: &Now, new: &File) -> Saved<()> {
    let lost = |_| Stop::Failed("rights");
    if new.metadata()?.gid() != now.meta.gid() {
        std::os::unix::fs::fchown(new, None, Some(now.meta.gid()))
            .map_err(|_| Stop::Failed("rights"))?;
    }
    let mode = now.meta.mode() & 0o777;
    new.set_permissions(Permissions::from_mode(mode))
        .map_err(|_| Stop::Failed("rights"))?;
    let mut names = vec![0u8; 64 * 1024];
    let n = match sys::flistxattr(&now.file, &mut names[..]) {
        Ok(n) => n,
        Err(Errno::OPNOTSUPP) => 0,
        Err(e) => return Err(lost(e)),
    };
    for name in names[..n].split(|b| *b == 0).filter(|s| !s.is_empty()) {
        // The system labels a new file itself; programs may not copy these.
        if name.starts_with(b"security.") {
            continue;
        }
        let mut value = vec![0u8; 64 * 1024];
        let size = sys::fgetxattr(&now.file, name, &mut value[..]).map_err(lost)?;
        sys::fsetxattr(new, name, &value[..size], sys::XattrFlags::empty()).map_err(lost)?;
    }
    let m = new.metadata()?;
    if m.mode() & 0o7777 != mode || m.gid() != now.meta.gid() || m.uid() != now.meta.uid() {
        return Err(Stop::Failed("rights"));
    }
    Ok(())
}

/// The private folder of one document inside the store.
struct Shelf(PathBuf);
struct Earlier {
    name: String,
    number: u64,
    modified: u64,
    revision: String,
}
fn earlier_name(name: &str) -> Option<Earlier> {
    let digits = |s: &str| (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then_some(());
    let mut parts = name.strip_suffix(".gmd")?.splitn(3, '-');
    let (number, modified, revision) = (parts.next()?, parts.next()?, parts.next()?);
    digits(number)?;
    digits(modified)?;
    if !editor_io::revision_valid(revision) {
        return None;
    }
    Some(Earlier {
        name: name.to_owned(),
        number: number.parse().ok()?,
        modified: modified.parse().ok()?,
        revision: revision.to_owned(),
    })
}
fn private_folder(path: &Path, create: bool) -> Saved<bool> {
    let denied = |_| Stop::Failed("store");
    if create {
        if let Err(e) = DirBuilder::new().mode(0o700).recursive(true).create(path) {
            return Err(match Stop::from(e) {
                Stop::Failed("full") => Stop::Failed("full"),
                _ => Stop::Failed("store"),
            });
        }
    }
    let m = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if !create && e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(denied(e)),
    };
    if !m.is_dir() || m.uid() != rustix::process::geteuid().as_raw() {
        return Err(Stop::Failed("store"));
    }
    if m.mode() & 0o077 != 0 {
        fs::set_permissions(path, Permissions::from_mode(0o700)).map_err(denied)?;
    }
    Ok(true)
}
impl Shelf {
    fn path(store: &Path, file: &Path) -> Saved<PathBuf> {
        if !store.is_absolute() {
            return Err(Stop::Refused("require an absolute store".into()));
        }
        Ok(store.join(editor::revision(file.as_os_str().as_bytes())))
    }
    /// None when nothing was ever kept for this document.
    fn find(store: &Path, file: &Path) -> Saved<Option<Self>> {
        let path = Self::path(store, file)?;
        Ok((private_folder(store, false)? && private_folder(&path, false)?).then_some(Self(path)))
    }
    fn create(store: &Path, file: &Path) -> Saved<Self> {
        let path = Self::path(store, file)?;
        private_folder(store, true)?;
        private_folder(&path, true)?;
        let shelf = Self(path);
        // For someone who wants to know later which document this folder belongs to.
        let about = shelf.0.join("document.json");
        if fs::symlink_metadata(&about).is_err() {
            shelf.put(
                "document.json",
                &serde_json::to_vec(&json!({"version":1,"path":file.to_string_lossy()}))
                    .map_err(|_| Stop::Failed("store"))?,
            )?;
        }
        Ok(shelf)
    }
    /// One program at a time works on one document.
    fn lock(&self) -> Saved<File> {
        let folder = File::open(&self.0).map_err(|_| Stop::Failed("store"))?;
        let start = std::time::Instant::now();
        loop {
            match folder.try_lock() {
                Ok(()) => return Ok(folder),
                Err(fs::TryLockError::WouldBlock) if start.elapsed() < LOCK_WAIT => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(fs::TryLockError::WouldBlock) => return Err(Stop::Failed("busy")),
                Err(_) => return Err(Stop::Failed("store")),
            }
        }
    }
    /// Complete and synced under this name, or not there.
    fn put(&self, name: &str, bytes: &[u8]) -> Saved<()> {
        let kept = |e: io::Error| match Stop::from(e) {
            Stop::Failed("full") => Stop::Failed("full"),
            _ => Stop::Failed("store"),
        };
        let part = self.0.join(random_name(".part-")?);
        let write = || -> io::Result<()> {
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&part)?;
            f.write_all(bytes)?;
            room(if name == JOURNAL {
                "journal"
            } else {
                "earlier"
            })?;
            f.sync_all()?;
            fs::rename(&part, self.0.join(name))?;
            self.sync()
        };
        write().map_err(|e| {
            let _ = fs::remove_file(&part);
            kept(e)
        })
    }
    fn sync(&self) -> io::Result<()> {
        File::open(&self.0)?.sync_all()
    }
    /// Newest first.
    fn all(&self) -> Saved<Vec<Earlier>> {
        let mut found: Vec<_> = fs::read_dir(&self.0)
            .map_err(|_| Stop::Failed("store"))?
            .filter_map(|e| earlier_name(e.ok()?.file_name().to_str()?))
            .collect();
        found.sort_by(|a, b| b.number.cmp(&a.number).then_with(|| b.name.cmp(&a.name)));
        Ok(found)
    }
    fn read(&self, e: &Earlier) -> Saved<Vec<u8>> {
        let mut f = open_regular(&self.0.join(&e.name))?;
        if !f.metadata()?.is_file() {
            return Err(Stop::Failed("damaged"));
        }
        let bytes = bounded(&mut f).map_err(|_| Stop::Failed("damaged"))?;
        if editor::revision(&bytes) != e.revision {
            return Err(Stop::Failed("damaged"));
        }
        Ok(bytes)
    }
    /// Returns the new name, or None when the newest one already is this text.
    fn keep(&self, bytes: &[u8], modified: u64) -> Saved<Option<String>> {
        let revision = editor::revision(bytes);
        let all = self.all()?;
        if let Some(e) = all.first() {
            if e.revision == revision && self.read(e).is_ok() {
                return Ok(None);
            }
        }
        let number = all.first().map_or(1, |e| e.number.saturating_add(1));
        let name = format!("{number:06}-{modified}-{revision}.gmd");
        self.put(&name, bytes)?;
        Ok(Some(name))
    }
    /// Tidying never decides whether a save worked.
    fn tidy(&self) {
        for e in self.all().unwrap_or_default().iter().skip(KEPT) {
            let _ = fs::remove_file(self.0.join(&e.name));
        }
        if let Ok(entries) = fs::read_dir(&self.0) {
            for e in entries.flatten() {
                if e.file_name().as_bytes().starts_with(b".part-") {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
        let _ = self.sync();
    }
    fn drop_journal(&self) {
        let _ = fs::remove_file(self.0.join(JOURNAL));
        let _ = self.sync();
    }
}

/// A save that has begun: which file holds the new text, and both digests.
struct Journal {
    stage: String,
    before: String,
    after: String,
    started: u64,
}
fn stage_name(name: &str) -> bool {
    name.strip_prefix(".goreemark-save-")
        .is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}
impl Journal {
    fn write(&self, shelf: &Shelf, file: &Path) -> Saved<()> {
        let v = json!({"version":1,"kind":"goreemark-unfinished-save","path":file.to_string_lossy(),
            "stage":self.stage,"before":self.before,"after":self.after,"started":self.started});
        shelf.put(
            JOURNAL,
            &serde_json::to_vec(&v).map_err(|_| Stop::Failed("store"))?,
        )
    }
    /// A record that is not ours in every field is not used.
    fn read(shelf: &Shelf) -> Option<Self> {
        let mut bytes = Vec::new();
        open_regular(&shelf.0.join(JOURNAL))
            .ok()?
            .take((MAX_JOURNAL + 1) as u64)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() > MAX_JOURNAL {
            return None;
        }
        let v: Value = serde_json::from_slice(&bytes).ok()?;
        let text = |k: &str| v[k].as_str().map(str::to_owned);
        let j = Self {
            stage: text("stage")?,
            before: text("before")?,
            after: text("after")?,
            started: v["started"].as_u64()?,
        };
        (v["version"] == 1
            && v["kind"] == "goreemark-unfinished-save"
            && stage_name(&j.stage)
            && editor_io::revision_valid(&j.before)
            && editor_io::revision_valid(&j.after))
        .then_some(j)
    }
}
/// The complete new text of a save that was stopped before the two changed places.
struct Unfinished {
    journal: Journal,
    text: Vec<u8>,
}
/// Finish what needs no question, and return what does.
fn settle(shelf: &Shelf, folder: &Path, file: &Path) -> Saved<Option<Unfinished>> {
    let Some(journal) = Journal::read(shelf) else {
        return Ok(None);
    };
    let stage = folder.join(&journal.stage);
    let staged = look(&stage);
    let done = |keep: Option<&Now>| -> Saved<()> {
        if let Some(n) = keep {
            shelf.keep(&n.bytes, n.modified())?;
        }
        if staged.is_ok() || fs::symlink_metadata(&stage).is_ok_and(|m| m.is_file()) {
            fs::remove_file(&stage)?;
            let _ = File::open(folder).and_then(|f| f.sync_all());
        }
        shelf.drop_journal();
        Ok(())
    };
    let in_place = look(file).is_ok_and(|n| n.revision == journal.after);
    match &staged {
        // They changed places: what is left over is the text from before.
        Ok(old) if in_place => done((old.revision != journal.after).then_some(old))?,
        Ok(new) if new.revision == journal.after => {
            return Ok(Some(Unfinished {
                text: new.bytes.clone(),
                journal,
            }))
        }
        // Stopped before the new text was complete. The file was never touched.
        _ => done(None)?,
    }
    Ok(None)
}

#[cfg(test)]
fn stopped(point: &str) {
    if std::env::var("GMD_SAVE_STOP").is_ok_and(|p| p == point) {
        std::process::abort();
    }
}
#[cfg(not(test))]
fn stopped(_: &str) {}
#[cfg(test)]
thread_local! {static FULL:std::cell::Cell<&'static str>=const{std::cell::Cell::new("")};}
#[cfg(test)]
fn room(point: &str) -> io::Result<()> {
    if FULL.with(|f| f.get() == point) {
        return Err(ErrorKind::StorageFull.into());
    }
    Ok(())
}
#[cfg(not(test))]
fn room(_: &str) -> io::Result<()> {
    Ok(())
}
#[cfg(test)]
thread_local! {static MEANWHILE:std::cell::RefCell<Option<Box<dyn FnOnce()>>>=const{std::cell::RefCell::new(None)};}
#[cfg(test)]
fn meanwhile() {
    if let Some(f) = MEANWHILE.with(|m| m.borrow_mut().take()) {
        f();
    }
}
#[cfg(not(test))]
fn meanwhile() {}

/// Let the two files change places, and prove what came out.
/// `now` is what the file must hold; `new` is the digest of the complete staged text.
fn change_places(
    folder: &Path,
    file: &Path,
    stage: &str,
    now: &Now,
    new: &str,
    shelf: &Shelf,
) -> Saved<()> {
    let dir = File::open(folder)?;
    let name = file.file_name().ok_or(Stop::Failed("missing"))?;
    let exchange = || sys::renameat_with(&dir, stage, &dir, name, RenameFlags::EXCHANGE);
    meanwhile();
    exchange().map_err(|e| match e {
        Errno::INVAL | Errno::NOSYS | Errno::OPNOTSUPP => Stop::Failed("unsupported"),
        e => e.into(),
    })?;
    stopped("changed");
    let staged = folder.join(stage);
    let out = look(&staged);
    let expected = out.as_ref().is_ok_and(|o| {
        o.meta.ino() == now.meta.ino()
            && o.meta.dev() == now.meta.dev()
            && o.bytes == now.bytes
            && o.meta.mode() == now.meta.mode()
            && o.meta.gid() == now.meta.gid()
            && o.meta.nlink() == 1
    });
    if !expected {
        // Someone was faster. Give the place back; what comes out must be our own text.
        exchange()?;
        match look(&staged) {
            Ok(ours) if ours.revision == new => (),
            // Changed once more in between. That text is not lost either.
            Ok(other) => {
                shelf.keep(&other.bytes, other.modified())?;
            }
            Err(_) => return Err(Stop::Failed("failed")),
        }
        return Err(Stop::Changed);
    }
    dir.sync_all()?;
    stopped("synced");
    if look(file).is_ok_and(|n| n.revision == new) {
        Ok(())
    } else {
        Err(Stop::Changed)
    }
}

/// Everything that one Save needs. `over` is the text that the person agreed to replace.
pub struct Request<'a> {
    pub path: &'a Path,
    pub store: &'a Path,
    pub base: Base<'a>,
    pub over: &'a str,
    pub keep: bool,
}
fn save_inner(r: &Request, draft: &[u8]) -> Saved<Value> {
    if !editor_io::revision_valid(r.over) {
        return Err(Stop::Refused("invalid revision".into()));
    }
    let new = prepare_gui(&r.base.bytes()?, r.base.revision, draft)?.into_bytes();
    let after = editor::revision(&new);
    let (folder, file) = place(r.path)?;
    let first = look(&file)?;
    // The answer of an earlier try may be lost although the text is already in the file.
    let there = |revision: &str| revision == r.over || revision == after;
    if !there(&first.revision) {
        return Err(Stop::Changed);
    }
    replaceable(&folder, &first)?;
    let shelf = Shelf::create(r.store, &file)?;
    let _lock = shelf.lock()?;
    // The window that saves now has a newer text. An older unfinished one is kept, not asked about.
    if let Some(old) = settle(&shelf, &folder, &file)? {
        if old.journal.after != after {
            shelf.keep(&old.text, old.journal.started)?;
        }
        fs::remove_file(folder.join(&old.journal.stage))?;
        shelf.drop_journal();
    }
    let now = look(&file)?;
    if !there(&now.revision) {
        return Err(Stop::Changed);
    }
    if now.bytes == new {
        return Ok(
            json!({"version":1,"saved":true,"state":"saved","previous_revision":r.over,"revision":after,"kept":false,"modified":now.modified()}),
        );
    }
    let journal = Journal {
        stage: random_name(".goreemark-save-")?,
        before: now.revision.clone(),
        after: after.clone(),
        started: millis(SystemTime::now()),
    };
    journal.write(&shelf, &file)?;
    stopped("journal");
    let stage = folder.join(&journal.stage);
    let mut kept = None;
    let result = (|| -> Saved<()> {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&stage)?;
        keep_rights(&now, &f)?;
        stopped("empty");
        let half = new.len() / 2;
        f.write_all(&new[..half])?;
        room("stage")?;
        stopped("half");
        f.write_all(&new[half..])?;
        f.sync_all()?;
        drop(f);
        let written = look(&stage)?;
        if written.bytes != new {
            return Err(Stop::Failed("failed"));
        }
        File::open(&folder)?.sync_all()?;
        stopped("staged");
        // A text of someone else is always kept, whatever the setting says.
        if r.keep || r.over != r.base.revision {
            kept = shelf.keep(&now.bytes, now.modified())?;
        }
        stopped("kept");
        change_places(&folder, &file, &journal.stage, &now, &after, &shelf)
    })();
    if let Err(stop) = result {
        // Only our own leftovers go. If the new text is in place after all, the journal stays for `settle`.
        if !look(&file).is_ok_and(|n| n.revision == after) {
            let _ = fs::remove_file(&stage);
            if let Some(name) = &kept {
                let _ = fs::remove_file(shelf.0.join(name));
            }
            shelf.drop_journal();
        }
        return Err(stop);
    }
    fs::remove_file(&stage)?;
    stopped("removed");
    shelf.drop_journal();
    shelf.tidy();
    let kept = r.keep || r.over != r.base.revision;
    Ok(
        json!({"version":1,"saved":true,"state":"saved","previous_revision":r.over,"revision":after,"kept":kept,"modified":look(&file)?.modified()}),
    )
}
fn answer(result: Saved<Value>, path: &Path) -> Result<Value, String> {
    match result {
        Ok(v) => Ok(v),
        Err(Stop::Refused(s)) => Err(s),
        Err(Stop::Failed(reason)) => {
            Ok(json!({"version":1,"saved":false,"state":"failed","reason":reason}))
        }
        Err(Stop::Changed) => match place(path).and_then(|(_, file)| look(&file)) {
            Ok(n) => Ok(
                json!({"version":1,"saved":false,"state":"changed","revision":n.revision,"modified":n.modified()}),
            ),
            Err(Stop::Failed(reason)) => {
                Ok(json!({"version":1,"saved":false,"state":"failed","reason":reason}))
            }
            Err(_) => Ok(json!({"version":1,"saved":false,"state":"failed","reason":"failed"})),
        },
    }
}
/// Save the draft in its own file. `saved` is true only when the file was read back.
pub fn save(r: &Request, draft: &[u8]) -> Result<Value, String> {
    answer(save_inner(r, draft), r.path)
}

/// Save the draft as a new file. Needs no file of the text it started from, so it also
/// works after another program changed or deleted that file.
pub fn save_copy(base: &Base, draft: &[u8], dest: &Path) -> Result<Value, String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmd") {
        return Err("choose an absolute new .gmd destination".into());
    }
    let new = prepare_gui(&base.bytes()?, base.revision, draft)?;
    publish(dest, new.as_bytes(), MAX_SOURCE, || Ok(()))?;
    let revision = editor::revision(new.as_bytes());
    Ok(json!({"version":1,"saved":true,"previous_revision":base.revision,"revision":revision}))
}

fn words(stop: Stop) -> String {
    match stop {
        Stop::Refused(s) => s,
        Stop::Failed(s) => format!("not available: {s}"),
        Stop::Changed => "source revision conflict".into(),
    }
}
/// Like `editor_io::open`, and also: can this file be saved, and was a save stopped?
pub fn begin(path: &Path, store: &Path) -> Result<Value, String> {
    let bytes = editor_io::read(path)?;
    let mut reply = editor_io::open(&bytes)?;
    let mut state = |saveable: bool, reason: &str, modified: u64, unfinished: Value| {
        reply["file"] = json!({"saveable":saveable,"reason":reason,"modified":modified});
        reply["unfinished"] = unfinished;
    };
    let (folder, file) = match place(path) {
        Ok(p) => p,
        Err(Stop::Failed(s)) => {
            state(false, s, 0, Value::Null);
            return Ok(reply);
        }
        Err(e) => return Err(words(e)),
    };
    let mut unfinished = Value::Null;
    if let Ok(Some(shelf)) = Shelf::find(store, &file) {
        // Busy or unreadable: opening is still safe, and Save says what is wrong.
        if let Ok(_lock) = shelf.lock() {
            if let Ok(Some(u)) = settle(&shelf, &folder, &file) {
                if let (Ok((newer, _)), Ok((here, _))) = (normalized(&u.text), normalized(&bytes)) {
                    unfinished = json!({"revision":u.journal.after,"started":u.journal.started,
                        "difference":diff_texts(&here,&newer)});
                }
            }
        }
    }
    let now = look(&file).map_err(words)?;
    if now.bytes != bytes {
        return Err("file changed while it was opened".into());
    }
    match replaceable(&folder, &now) {
        Ok(()) => state(true, "", now.modified(), unfinished),
        Err(Stop::Failed(s)) => state(false, s, now.modified(), unfinished),
        Err(e) => return Err(words(e)),
    }
    Ok(reply)
}
/// Answer the question that `begin` asked. The text that is not used is kept.
pub fn finish(
    path: &Path,
    store: &Path,
    newer: bool,
    current: &str,
    after: &str,
) -> Result<Value, String> {
    let inner = || -> Saved<Value> {
        let (folder, file) = place(path)?;
        let shelf = Shelf::find(store, &file)?.ok_or(Stop::Failed("missing"))?;
        let _lock = shelf.lock()?;
        let u = settle(&shelf, &folder, &file)?.ok_or(Stop::Failed("missing"))?;
        let now = look(&file)?;
        if now.revision != current || u.journal.after != after {
            return Err(Stop::Changed);
        }
        let stage = folder.join(&u.journal.stage);
        if newer {
            replaceable(&folder, &now)?;
            // It must be a document that the editor can open.
            editor_io::open(&u.text)?;
            let handle = OpenOptions::new().read(true).open(&stage)?;
            keep_rights(&now, &handle)?;
            let kept = shelf.keep(&now.bytes, now.modified())?;
            stopped("kept");
            if let Err(e) = change_places(&folder, &file, &u.journal.stage, &now, after, &shelf) {
                if let Some(name) = kept {
                    let _ = fs::remove_file(shelf.0.join(name));
                }
                return Err(e);
            }
        } else {
            shelf.keep(&u.text, u.journal.started)?;
        }
        fs::remove_file(&stage)?;
        shelf.drop_journal();
        shelf.tidy();
        Ok(json!({"version":1,"saved":true,"state":if newer{"newer"}else{"kept"}}))
    };
    answer(inner(), path)
}

/// Exact difference between the draft and the file as it is now. Writes nothing.
pub fn compare_file(path: &Path, draft: &[u8]) -> Result<Value, String> {
    gui_text(draft)?;
    let text = std::str::from_utf8(draft).map_err(|_| "invalid UTF-8")?;
    let (_, file) = place(path).map_err(words)?;
    let now = look(&file).map_err(words)?;
    let (here, _) = normalized(&now.bytes)?;
    Ok(
        json!({"version":1,"revision":now.revision,"modified":now.modified(),"difference":diff_texts(&here,text)}),
    )
}
fn changed_lines(d: &Value) -> u64 {
    let rows = d["rows"].as_array().map_or(&[][..], Vec::as_slice);
    let count = |kind: &str| rows.iter().filter(|r| r["kind"] == kind).count() as u64;
    if d["detail"] == "complete" {
        count("removed").max(count("added"))
    } else {
        d["left_changed_lines"]
            .as_u64()
            .max(d["right_changed_lines"].as_u64())
            .unwrap_or(0)
    }
}
fn shelf_of(path: &Path, store: &Path) -> Result<Option<Shelf>, String> {
    let (_, file) = place(path).map_err(words)?;
    Shelf::find(store, &file).map_err(words)
}
/// The texts from before the last saves, newest first, compared with the draft.
pub fn list_earlier(path: &Path, store: &Path, draft: &[u8]) -> Result<Value, String> {
    gui_text(draft)?;
    let text = std::str::from_utf8(draft).map_err(|_| "invalid UTF-8")?;
    let Some(shelf) = shelf_of(path, store)? else {
        return Ok(json!({"version":1,"entries":[],"folder":""}));
    };
    let mut entries = Vec::new();
    for e in shelf.all().map_err(words)?.iter().take(KEPT) {
        // A damaged one is not offered.
        let Ok(bytes) = shelf.read(e) else { continue };
        let Ok((old, _)) = normalized(&bytes) else {
            continue;
        };
        entries.push(json!({"id":e.name,"modified":e.modified,"revision":e.revision,"changed":changed_lines(&diff_texts(&old,text))}));
    }
    Ok(json!({"version":1,"entries":entries,"folder":shelf.0.to_string_lossy()}))
}
fn one_earlier(path: &Path, store: &Path, id: &str) -> Result<(Earlier, Vec<u8>), String> {
    let e = earlier_name(id).ok_or("invalid earlier text")?;
    let shelf = shelf_of(path, store)?.ok_or("no earlier text")?;
    let bytes = shelf.read(&e).map_err(words)?;
    Ok((e, bytes))
}
/// One earlier text and its exact difference from the draft. Writes nothing.
pub fn open_earlier(path: &Path, store: &Path, id: &str, draft: &[u8]) -> Result<Value, String> {
    gui_text(draft)?;
    let text = std::str::from_utf8(draft).map_err(|_| "invalid UTF-8")?;
    let (e, bytes) = one_earlier(path, store, id)?;
    let (source, _) = normalized(&bytes)?;
    Ok(
        json!({"version":1,"id":e.name,"modified":e.modified,"revision":e.revision,"difference":diff_texts(&source,text),"source":source}),
    )
}
/// Save one earlier text as a new file. Never replaces a file.
pub fn copy_earlier(path: &Path, store: &Path, id: &str, dest: &Path) -> Result<Value, String> {
    if !dest.is_absolute() || dest.extension().and_then(|x| x.to_str()) != Some("gmd") {
        return Err("choose an absolute new .gmd destination".into());
    }
    let (e, bytes) = one_earlier(path, store, id)?;
    publish(dest, &bytes, MAX_SOURCE, || Ok(()))?;
    Ok(json!({"version":1,"saved":true,"revision":e.revision}))
}
/// Delete the earlier texts of this document. The document is not touched.
pub fn clear_earlier(path: &Path, store: &Path) -> Result<Value, String> {
    let mut removed = 0;
    if let Some(shelf) = shelf_of(path, store)? {
        let _lock = shelf.lock().map_err(words)?;
        for e in shelf.all().map_err(words)? {
            fs::remove_file(shelf.0.join(&e.name)).map_err(|_| "cannot delete an earlier text")?;
            removed += 1;
        }
        shelf
            .sync()
            .map_err(|_| "deletion is not confirmed on disk")?;
    }
    Ok(json!({"version":1,"cleared":true,"removed":removed}))
}

#[cfg(test)]
#[path = "file_save_tests.rs"]
mod tests;
