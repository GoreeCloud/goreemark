use super::*;
use std::process::Command;

const OLD: &str = "<!-- goreemark:0.1 -->\n# Guide\n\nOld\n";
const NEW: &str = "<!-- goreemark:0.1 -->\n# Guide\n\nOld\nNew\n";
const OTHER: &str = "<!-- goreemark:0.1 -->\n# Guide\n\nFrom another program\n";

struct Room(PathBuf);
impl Drop for Room {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0.join("docs"), Permissions::from_mode(0o755));
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Room {
    fn new() -> Self {
        let Ok(name) = random_name("goreemark-save-test-") else {
            panic!("no random name")
        };
        let p = fs::canonicalize(std::env::temp_dir()).unwrap().join(name);
        fs::create_dir_all(p.join("docs")).unwrap();
        fs::set_permissions(p.join("docs"), Permissions::from_mode(0o755)).unwrap();
        let r = Self(p);
        r.put("guide.gmd", OLD, 0o644);
        r
    }
    fn put(&self, name: &str, text: &str, mode: u32) {
        let p = self.docs().join(name);
        fs::write(&p, text).unwrap();
        fs::set_permissions(&p, Permissions::from_mode(mode)).unwrap();
    }
    fn docs(&self) -> PathBuf {
        self.0.join("docs")
    }
    fn file(&self) -> PathBuf {
        self.docs().join("guide.gmd")
    }
    fn store(&self) -> PathBuf {
        self.0.join("data/earlier")
    }
    fn text(&self) -> String {
        fs::read_to_string(self.file()).unwrap()
    }
    fn save_as(&self, base: &str, over: &str, draft: &str, keep: bool) -> Value {
        let lf = base.replace("\r\n", "\n");
        let request = Request {
            path: &self.file(),
            store: &self.store(),
            base: Base {
                revision: &editor::revision(base.as_bytes()),
                crlf: base.contains('\r'),
                text: lf.as_bytes(),
            },
            over: &editor::revision(over.as_bytes()),
            keep,
        };
        save(&request, draft.as_bytes()).unwrap()
    }
    fn save(&self, base: &str, draft: &str) -> Value {
        self.save_as(base, base, draft, true)
    }
    fn list(&self) -> Vec<Value> {
        list_earlier(&self.file(), &self.store(), NEW.as_bytes()).unwrap()["entries"]
            .as_array()
            .unwrap()
            .clone()
    }
    fn earlier(&self) -> Vec<String> {
        self.list()
            .iter()
            .map(|e| {
                open_earlier(
                    &self.file(),
                    &self.store(),
                    e["id"].as_str().unwrap(),
                    NEW.as_bytes(),
                )
                .unwrap()["source"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    }
    /// Nothing of ours may stay beside the document.
    fn clean(&self) {
        let names: Vec<_> = fs::read_dir(self.docs())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n.starts_with(".goreemark"))
            .collect();
        assert!(names.is_empty(), "{names:?}");
    }
    fn begin(&self) -> Value {
        begin(&self.file(), &self.store()).unwrap()
    }
}
fn failed(v: &Value, reason: &str) {
    assert_eq!(
        (&v["saved"], &v["state"], &v["reason"]),
        (&json!(false), &json!("failed"), &json!(reason)),
        "{v}"
    );
}

#[test]
fn the_same_file_gets_the_text_and_keeps_its_rights() {
    let _turn = crate::editor_io::test_turn();
    for mode in [0o600, 0o640, 0o644, 0o664, 0o755] {
        let r = Room::new();
        r.put("guide.gmd", OLD, mode);
        let labelled = sys::setxattr(r.file(), "user.note", b"mine", sys::XattrFlags::empty());
        let v = r.save(OLD, NEW);
        assert_eq!((&v["saved"], &v["kept"]), (&json!(true), &json!(true)));
        assert_eq!(v["revision"], editor::revision(NEW.as_bytes()));
        assert_eq!(r.text(), NEW);
        let m = fs::metadata(r.file()).unwrap();
        assert_eq!((m.mode() & 0o7777, m.nlink()), (mode, 1));
        if labelled.is_ok() {
            let mut value = [0u8; 16];
            let n = sys::getxattr(r.file(), "user.note", &mut value[..]).unwrap();
            assert_eq!(&value[..n], b"mine");
        }
        assert_eq!(r.earlier(), [OLD]);
        assert_eq!(r.list()[0]["changed"], 1);
        r.clean();
        // The store is private, whatever the document's own rights are.
        for e in fs::read_dir(r.store()).unwrap().flatten() {
            assert_eq!(e.metadata().unwrap().mode() & 0o777, 0o700);
            for f in fs::read_dir(e.path()).unwrap().flatten() {
                assert_eq!(f.metadata().unwrap().mode() & 0o777, 0o600);
            }
        }
    }
}
#[test]
fn windows_line_endings_stay() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    let (old, new) = (OLD.replace('\n', "\r\n"), NEW.replace('\n', "\r\n"));
    r.put("guide.gmd", &old, 0o644);
    assert_eq!(r.save(&old, NEW)["saved"], true);
    assert_eq!(r.text(), new);
    assert_eq!(r.earlier(), [OLD]);
    let id = r.list()[0]["id"].as_str().unwrap().to_owned();
    let copy = r.docs().join("copy.gmd");
    copy_earlier(&r.file(), &r.store(), &id, &copy).unwrap();
    assert_eq!(fs::read_to_string(&copy).unwrap(), old);
    assert!(copy_earlier(&r.file(), &r.store(), &id, &copy).is_err());
}
#[test]
fn ten_earlier_texts_stay_and_can_be_deleted() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    let text = |n: usize| format!("{OLD}Line {n}\n");
    let mut before = OLD.to_owned();
    for n in 0..14 {
        assert_eq!(r.save(&before, &text(n))["saved"], true);
        before = text(n);
    }
    let kept = r.earlier();
    assert_eq!(kept, (3..13).rev().map(text).collect::<Vec<_>>());
    // Switched off: this text is not added, and the others stay.
    assert_eq!(r.save_as(&before, &before, NEW, false)["kept"], false);
    assert_eq!(r.earlier(), kept);
    assert_eq!(
        clear_earlier(&r.file(), &r.store()).unwrap()["removed"],
        KEPT
    );
    assert!(r.list().is_empty());
    assert_eq!(r.text(), NEW);
}
#[test]
fn another_program_is_never_written_over() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    r.put("guide.gmd", OTHER, 0o644);
    let v = r.save(OLD, NEW);
    assert_eq!(
        (&v["saved"], &v["state"]),
        (&json!(false), &json!("changed"))
    );
    assert_eq!(v["revision"], editor::revision(OTHER.as_bytes()));
    assert_eq!(r.text(), OTHER);
    let d = compare_file(&r.file(), NEW.as_bytes()).unwrap();
    assert_eq!(d["difference"]["identical"], false);
    // The person looked and chose their own text: the other one is kept, also when switched off.
    let v = r.save_as(OLD, OTHER, NEW, false);
    assert_eq!((&v["saved"], &v["kept"]), (&json!(true), &json!(true)));
    assert_eq!(r.text(), NEW);
    assert_eq!(r.earlier(), [OTHER]);
    r.clean();
}
#[test]
fn a_change_in_the_last_moment_is_found_and_given_back() {
    let _turn = crate::editor_io::test_turn();
    for in_place in [true, false] {
        let r = Room::new();
        let (file, beside) = (r.file(), r.docs().join("beside"));
        MEANWHILE.with(|m| {
            *m.borrow_mut() = Some(Box::new(move || {
                if in_place {
                    fs::write(&file, OTHER).unwrap();
                } else {
                    fs::write(&beside, OTHER).unwrap();
                    fs::rename(&beside, &file).unwrap();
                }
            }));
        });
        let v = r.save(OLD, NEW);
        assert_eq!(
            (&v["saved"], &v["state"]),
            (&json!(false), &json!("changed"))
        );
        assert_eq!(v["revision"], editor::revision(OTHER.as_bytes()));
        assert_eq!(r.text(), OTHER);
        assert!(r.list().is_empty());
        assert!(r.begin()["unfinished"].is_null());
        r.clean();
    }
}
#[test]
fn a_lost_answer_can_be_asked_again() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    assert_eq!(r.save(OLD, NEW)["saved"], true);
    let again = r.save(OLD, NEW);
    assert_eq!(again["saved"], true);
    assert_eq!(again["revision"], editor::revision(NEW.as_bytes()));
    assert_eq!(
        (r.text().as_str(), r.earlier()),
        (NEW, vec![OLD.to_owned()])
    );
}
#[test]
fn a_copy_needs_no_original() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    fs::remove_file(r.file()).unwrap();
    let revision = editor::revision(OLD.as_bytes());
    let base = Base {
        revision: &revision,
        crlf: false,
        text: OLD.as_bytes(),
    };
    let dest = r.docs().join("copy.gmd");
    assert_eq!(
        save_copy(&base, NEW.as_bytes(), &dest).unwrap()["saved"],
        true
    );
    assert_eq!(fs::read_to_string(&dest).unwrap(), NEW);
    assert!(save_copy(&base, OLD.as_bytes(), &dest).is_err());
    assert_eq!(fs::read_to_string(&dest).unwrap(), NEW);
}
#[test]
fn a_deleted_file_is_not_made_again() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    let file = r.file();
    MEANWHILE.with(|m| {
        *m.borrow_mut() = Some(Box::new(move || fs::remove_file(&file).unwrap()));
    });
    failed(&r.save(OLD, NEW), "missing");
    assert!(!r.file().exists());
    r.clean();
    failed(&r.save(OLD, NEW), "missing");
}
#[test]
fn a_full_disk_leaves_everything_as_it_was() {
    let _turn = crate::editor_io::test_turn();
    for point in ["journal", "stage", "earlier"] {
        let r = Room::new();
        assert_eq!(r.save(OLD, OTHER)["saved"], true);
        FULL.with(|f| f.set(point));
        failed(&r.save(OTHER, NEW), "full");
        FULL.with(|f| f.set(""));
        assert_eq!(r.text(), OTHER);
        assert_eq!(r.earlier(), [OLD]);
        assert!(r.begin()["unfinished"].is_null());
        r.clean();
        assert_eq!(r.save(OTHER, NEW)["saved"], true);
        assert_eq!(r.earlier(), [OTHER, OLD]);
    }
}
#[test]
fn what_cannot_be_kept_is_refused_before_writing() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    r.put("guide.gmd", OLD, 0o444);
    failed(&r.save(OLD, NEW), "read-only");
    assert_eq!(r.begin()["file"]["reason"], "read-only");
    r.put("other.gmd", OLD, 0o644);
    fs::remove_file(r.file()).unwrap();
    std::os::unix::fs::symlink("other.gmd", r.file()).unwrap();
    failed(&r.save(OLD, NEW), "link");
    fs::remove_file(r.file()).unwrap();
    fs::hard_link(r.docs().join("other.gmd"), r.file()).unwrap();
    failed(&r.save(OLD, NEW), "names");
    assert_eq!(r.begin()["file"]["reason"], "names");
    fs::remove_file(r.docs().join("other.gmd")).unwrap();
    assert_eq!(r.begin()["file"]["saveable"], true);
    fs::set_permissions(r.docs(), Permissions::from_mode(0o555)).unwrap();
    // Only the administrator may write here anyway.
    if !rustix::process::geteuid().is_root() {
        failed(&r.save(OLD, NEW), "denied");
        assert_eq!(r.begin()["file"]["reason"], "denied");
    }
    fs::set_permissions(r.docs(), Permissions::from_mode(0o755)).unwrap();
    assert_eq!(r.text(), OLD);
    // A store that is not a folder of ours.
    fs::create_dir_all(r.0.join("data")).unwrap();
    fs::write(r.store(), b"x").unwrap();
    failed(&r.save(OLD, NEW), "store");
    assert_eq!(r.text(), OLD);
    r.clean();
    // The draft keeps its header, and the base must be the text that was opened.
    let base = |text: &'static str| Base {
        revision: "0000000000000000000000000000000000000000000000000000000000000000",
        crlf: false,
        text: text.as_bytes(),
    };
    assert!(check(&base(OLD), NEW.as_bytes()).is_err());
    let good = editor::revision(OLD.as_bytes());
    let base = Base {
        revision: &good,
        crlf: false,
        text: OLD.as_bytes(),
    };
    assert!(check(&base, NEW.as_bytes()).is_ok());
    assert!(check(&base, b"no header").is_err());
}
#[test]
fn two_windows_at_once_never_mix() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    let drafts: Vec<String> = (0..6).map(|n| format!("{OLD}Window {n}\n")).collect();
    let replies: Vec<Value> = std::thread::scope(|s| {
        let handles: Vec<_> = drafts.iter().map(|d| s.spawn(|| r.save(OLD, d))).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let won: Vec<_> = (0..6).filter(|n| replies[*n]["saved"] == true).collect();
    assert_eq!(won.len(), 1, "{replies:?}");
    assert_eq!(r.text(), drafts[won[0]]);
    assert!(replies
        .iter()
        .all(|v| v["saved"] == true || v["state"] == "changed" || v["reason"] == "busy"));
    assert_eq!(r.earlier(), [OLD]);
    r.clean();
}
/// Runs only as the other program of the next test, and stops hard at one point.
#[test]
fn stopped_child() {
    let _turn = crate::editor_io::test_turn();
    let Some(root) = std::env::var_os("GMD_SAVE_ROOM") else {
        return;
    };
    let r = std::mem::ManuallyDrop::new(Room(root.into()));
    r.save(OLD, NEW);
}
#[test]
fn a_stop_at_any_moment_loses_no_text() {
    let _turn = crate::editor_io::test_turn();
    for point in [
        "journal", "empty", "half", "staged", "kept", "changed", "synced", "removed",
    ] {
        for newer in [true, false] {
            let r = Room::new();
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "file_save::tests::stopped_child"])
                .env("GMD_SAVE_STOP", point)
                .env("GMD_SAVE_ROOM", &r.0)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .unwrap();
            assert!(!status.success(), "{point} was not reached");
            let text = r.text();
            assert!(text == OLD || text == NEW, "{point}: a mixed file");
            let opened = r.begin();
            assert_eq!(opened["source"], text, "{point}");
            let u = &opened["unfinished"];
            // The question comes only while the complete newer text is still beside the file.
            assert_eq!(!u.is_null(), ["staged", "kept"].contains(&point), "{point}");
            if u.is_null() {
                r.clean();
                if text == NEW {
                    assert_eq!(r.earlier(), [OLD], "{point}");
                }
            } else {
                assert_eq!(text, OLD);
                assert_eq!(u["revision"], editor::revision(NEW.as_bytes()));
                assert_eq!(u["difference"]["right_changed_lines"], 1);
                let (now, after) = (
                    editor::revision(OLD.as_bytes()),
                    editor::revision(NEW.as_bytes()),
                );
                let wrong = finish(&r.file(), &r.store(), newer, &after, &after).unwrap();
                assert_eq!(wrong["state"], "changed");
                let v = finish(&r.file(), &r.store(), newer, &now, &after).unwrap();
                assert_eq!(v["saved"], true, "{v}");
                assert_eq!(r.text(), if newer { NEW } else { OLD });
                let other = if newer { OLD } else { NEW };
                assert_eq!(r.earlier()[0], other, "{point}");
                r.clean();
                assert!(r.begin()["unfinished"].is_null());
                assert_eq!(fs::metadata(r.file()).unwrap().mode() & 0o777, 0o644);
            }
            // The next save works as always.
            let text = r.text();
            assert_eq!(r.save(&text, OTHER)["saved"], true, "{point}");
            r.clean();
        }
    }
}
#[test]
fn a_window_that_is_still_open_saves_again_after_a_stop() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "file_save::tests::stopped_child"])
        .env("GMD_SAVE_STOP", "staged")
        .env("GMD_SAVE_ROOM", &r.0)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(!status.success());
    // Another text than the stopped one: both older ones are kept.
    assert_eq!(r.save(OLD, OTHER)["saved"], true);
    assert_eq!(r.text(), OTHER);
    assert_eq!(r.earlier(), [OLD, NEW]);
    r.clean();
}
#[test]
fn a_foreign_record_is_not_used() {
    let _turn = crate::editor_io::test_turn();
    let r = Room::new();
    assert_eq!(r.save(OLD, NEW)["saved"], true);
    let folder = fs::read_dir(r.store()).unwrap().next().unwrap().unwrap();
    r.put("precious.gmd", OTHER, 0o644);
    for stage in ["precious.gmd", "../docs/precious.gmd", ".goreemark-save-zz"] {
        fs::write(
            folder.path().join(JOURNAL),
            json!({"version":1,"kind":"goreemark-unfinished-save","path":"x","stage":stage,"before":"0".repeat(64),"after":editor::revision(OTHER.as_bytes()),"started":1}).to_string(),
        )
        .unwrap();
        assert!(r.begin()["unfinished"].is_null());
        assert!(r.docs().join("precious.gmd").exists());
    }
    // A damaged earlier text is not offered.
    let id = r.list()[0]["id"].as_str().unwrap().to_owned();
    fs::write(folder.path().join(&id), b"damaged").unwrap();
    assert!(r.list().is_empty());
    assert!(open_earlier(&r.file(), &r.store(), &id, NEW.as_bytes()).is_err());
    for id in ["../document.json", "document.json", "000001-1-x.gmd"] {
        assert!(open_earlier(&r.file(), &r.store(), id, NEW.as_bytes()).is_err());
    }
}
