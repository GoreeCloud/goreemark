"""Icon, start screen and application menu entries of the Linux programs.

Usage: python3 tools/check_native_start.py ENGINE NATIVE_BUILD_DIRECTORY
The build must be configured with -DGOREEMARK_ENGINE=ENGINE. Installs into a private
temporary directory only and starts the installed programs there. Requires xvfb-run,
xwininfo, xprop and desktop-file-validate. Set GMD_EVIDENCE to keep pictures for review.
"""
import configparser, hashlib, json, os, pathlib, re, subprocess, sys, tempfile, time
from check_media import fixture

# The official icon, byte for byte. Changing it needs the founder's approval in brand-assets.
ICON = "9f2ad6796c3697a2954b649312a3408563a9272226ea260f5cbcf006c888ebe4"
PROGRAMS = {"viewer": ("goreemark-form-host", "GoreeMark Viewer"), "editor": ("goreemark-editor", "GoreeMark Editor")}
repo = pathlib.Path(__file__).resolve().parent.parent


def out(*args, **kw):
    return subprocess.run([str(a) for a in args], capture_output=True, check=True, timeout=60, **kw).stdout


def window(title):
    for line in out("xwininfo", "-root", "-tree").decode(errors="replace").splitlines():
        # Qt also makes a small window with the same title but without a class.
        found = re.match(rf'\s*(0x[0-9a-f]+) "{re.escape(title)}": \("', line)
        if found:
            return found[1]


def children(pid):
    return [pathlib.Path(os.readlink(f"/proc/{c}/exe")) for c in pathlib.Path(f"/proc/{pid}/task/{pid}/children").read_text().split()]


def started(program, title, *args, engine=None):
    """Start an installed program, wait for its window and return the window's properties."""
    p = subprocess.Popen([str(program), *map(str, args)], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        for _ in range(150):
            assert p.poll() is None, p.communicate()
            found = window(title)
            if found and (engine is None or engine in children(p.pid)):
                break
            time.sleep(.1)
        else:
            raise AssertionError(f"{program.name}: no window or engine")
        time.sleep(1)
        assert p.poll() is None, p.communicate()
        # A folder that carries its own Qt uses no other one.
        own = program.parent.parent
        if (own / "lib").is_dir():
            loaded = {line.split()[-1] for line in pathlib.Path(f"/proc/{p.pid}/maps").read_text().splitlines() if re.search(r"libQt6|/plugins/|/qml/", line)}
            assert any("libqxcb" in f for f in loaded) and all(f.startswith(f"{own}/") for f in loaded), loaded
        return out("xprop", "-id", found, "WM_CLASS", "_NET_WM_ICON", "_KDE_NET_WM_DESKTOP_FILE").decode(errors="replace")
    finally:
        p.terminate()
        messages = p.communicate(timeout=10)[1].decode(errors="replace")
        assert not re.search(r"\.qml|rror|annot|SVG|svg", messages), messages


def installed(prefix, documents):
    engine = prefix / "bin/goreemark"
    for part, (binary, title) in PROGRAMS.items():
        program = prefix / "bin" / binary
        entry = f"com.goreecloud.goreemark.{part}"
        for args, child in (((), None), ((documents / "good.gmd",), engine if part == "viewer" else None), ((documents / "bad.gmd",), None)):
            seen = started(program, title, *args, engine=child)
            assert entry in seen and "Icon" in seen and f'"{binary}", "{title}"' in seen, seen
            print(part, "started", "with " + args[0].name if args else "from the menu", "|", seen.splitlines()[0])
        assert subprocess.run([str(program), "a", "b", "c", "d", "e", "f", "g", "h"], capture_output=True, timeout=20).returncode == 2


def main():
    engine, build = (pathlib.Path(a).resolve() for a in sys.argv[1:])
    cache = (build / "CMakeCache.txt").read_text()
    qt = pathlib.Path(re.search(r"^Qt6_DIR:PATH=(.+)$", cache, re.M)[1]).parents[1]
    clean = {k: v for k, v in os.environ.items() if not k.startswith("GMD_")}
    clean["QT_QUICK_BACKEND"] = "software"
    source = repo / "integration/freedesktop"
    # Every window that names a new file adds a missing ending. See SaveDialog.qml.
    assert [f.name for f in sorted((repo / "native/qml").glob("*.qml")) if "FileDialog.SaveFile" in f.read_text()] == ["SaveDialog.qml"]
    assert hashlib.sha256((source / "com.goreecloud.goreemark.svg").read_bytes()).hexdigest() == ICON
    with tempfile.TemporaryDirectory(prefix="gmd-native-start-") as tmp:
        p = pathlib.Path(tmp).resolve()
        docs = p / "documents"
        docs.mkdir(mode=0o700)
        good = b"<!-- goreemark:0.1 -->\n# Start\n\nA paragraph.\n"
        for name, data in {"good.gmd": good, "CAPS.GMD": good, "other.gmd": good, "note.md": b"# Note\n", "locked.gmdx.age": b"age-encryption.org/v1\n",
                           "bad.gmd": b"<!-- goreemark:0.1 -->\n\xff\xfe\n", "bad.gmdx": b"not a package",
                           "mixed.gmd": good + b"One\r\nTwo\n"}.items():
            (docs / name).write_bytes(data)
        (docs / "link.gmd").symlink_to("good.gmd")
        (docs / "folder.gmd").mkdir()
        (p / "sample.png").write_bytes(fixture())
        (docs / "good.gmdx").write_bytes(out(engine, "pack", repo / "examples/native-viewer.gmd", f"sample.png={p / 'sample.png'}"))
        # Real versions, signatures, a list and a save that was cut short, for the panels.
        def step(*args, data=b""):
            return json.loads(subprocess.run([str(engine), *map(str, args)], input=data, capture_output=True, check=True, timeout=30).stdout)

        def put(path, data):
            path.write_bytes(data)
            path.chmod(0o600)
            return path

        def sha(data):
            return hashlib.sha256(data).hexdigest()

        guide = b"<!-- goreemark:0.1 -->\n# Learning guide\n\n**Goal:** Make learning portable.\n\n| Topic | Status |\n|---|---|\n| Reading | Started |\n| Practice | %s |\n\n- [x] Read the introduction\n- [ ] Complete the exercise\n"
        put(docs / "Learning guide.gmd", guide % b"Started")
        for name in ("alex", "sam"):
            subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", name, "-f", str(p / name)], check=True, env=clean)
            put(docs / f"{name}.pub", (p / f"{name}.pub").read_bytes())
        previous = guide % b"New"
        for name, state, who in (("December 18", b"Open", "alex"), ("December 20", b"Planned", "alex"), ("December 23", b"Started", "sam")):
            old = put(p / "previous.gmd", previous)
            step("editor-revision-snapshot", old, sha(previous), docs / f"{name}.gmdrev", data=guide % state)
            previous = guide % state
            subprocess.run(["ssh-keygen", "-q", "-Y", "sign", "-f", str(p / who), "-n", "goreemark-gmdrev-v1", "-O", "hashalg=sha512", str(docs / f"{name}.gmdrev")], check=True, env=clean, stderr=subprocess.DEVNULL)
            (docs / f"{name}.gmdrev.sig").chmod(0o600)
        put(docs / "December 21.gmdrev", (docs / "December 20.gmdrev").read_bytes())
        step("editor-catalog-create", docs / "Learning guide list.gmdcat", *(docs / f"December {n}.gmdrev" for n in (18, 20, 21, 23)))
        put(docs / "December 21.gmdrev", (docs / "December 23.gmdrev").read_bytes())
        old, new = guide % b"Planned", guide % b"Started"
        cut = put(docs / "Cut short.gmd", old)
        step("editor-replace-local-with-receipt", cut, sha(old), docs / "Cut short backup.gmd", docs / "Cut short.gmdtxn", data=new)
        put(cut, old)
        put(docs / step("editor-read-save-receipt", docs / "Cut short.gmdtxn")["intent"]["stage"], new)
        # Documents to save, each in its own folder, with texts from before earlier saves.
        store, places, now = p / "data/goreemark/earlier", docs / "save", time.time()
        texts = [guide % b"Open", guide % b"Open" + b"- [ ] Look back\n", guide % b"Planned", guide % b"Started", guide % b"Started" + b"- [ ] Write a summary\n"]
        ages = (60 * 3600, 50 * 3600, 26 * 3600, 5 * 3600, 1500)
        for place in ("light", "dark", "narrow", "narrow-dark", "smallest", "wide-letters", "larger", "large", "large-narrow", "large-smallest"):
            (places / place).mkdir(parents=True)
            put(places / place / "Learning guide.gmd", texts[0])
            for i, text in enumerate(texts):
                document = places / place / "Learning guide.gmd"
                if i:
                    was = texts[i - 1]
                    assert step("editor-save", document, sha(was), "LF", len(was), sha(was), "keep", store, data=was + text)["saved"]
                os.utime(document, (now - ages[i],) * 2)
        locked = put(places / "Locked.gmd", texts[3])
        locked.chmod(0o444)
        # A save that was stopped when the new text was complete.
        halted, name = put(places / "Stopped.gmd", texts[3]), ".goreemark-save-0123456789abcdef"
        os.utime(halted, (now - ages[3],) * 2)
        put(places / name, texts[4])
        folder = store / sha(str(halted).encode())
        folder.mkdir(mode=0o700)
        put(folder / "unfinished.json", json.dumps({"version": 1, "kind": "goreemark-unfinished-save", "path": str(halted), "stage": name,
            "before": sha(texts[3]), "after": sha(texts[4]), "started": int((now - ages[4]) * 1000)}).encode())
        before = {f: f.read_bytes() for f in docs.iterdir() if f.is_file()}

        env = {**clean, "GMD_ENGINE": str(engine), "GMD_FIXTURES": str(docs), "GMD_EVIDENCE": os.environ.get("GMD_EVIDENCE", "")}
        # An engine that answers late, to type while a draft is being checked.
        slow = p / "slow-engine"
        slow.write_text(f"#!/bin/sh\n/bin/sleep 0.5\nexec '{engine}' \"$@\"\n")
        slow.chmod(0o700)
        env["GMD_SLOW_ENGINE"] = str(slow)
        env["GMD_DATA"] = str(p / "data")
        # Engines that answer like a full disk, and like a file that another program changed.
        for label, answer in (("FULL", {"version": 1, "saved": False, "state": "failed", "reason": "full"}),
                              ("CHANGED", {"version": 1, "saved": False, "state": "changed", "revision": sha(texts[4]), "modified": int((now - 420) * 1000)})):
            fake = p / f"{label.lower()}-engine"
            fake.write_text(f"#!/bin/sh\nif [ \"$1\" = editor-save ]; then /bin/cat > /dev/null; echo '{json.dumps(answer)}'; exit 0; fi\nexec '{engine}' \"$@\"\n")
            fake.chmod(0o700)
            env[f"GMD_{label}_ENGINE"] = str(fake)
        for label, suite in (("start screen", "tst_start.qml"), ("editor screen", "tst_editor_screen.qml")):
            r = subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1400x1000x24", str(build / "goreemark-start-tests"), "-input", str(repo / "native/tests" / suite), "-o", "-,txt"],
                               env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=1800)
            text = r.stdout.decode(errors="replace")
            totals = [line for line in text.splitlines() if line.startswith("Totals:")]
            assert r.returncode == 0 and len(totals) == 1 and " 0 failed, 0 skipped" in totals[0], text
            print(label, totals[0])
        # The new document of the test, read back here. Its first save never replaced anything.
        saved = b"<!-- goreemark:0.1 -->\n# milk\n\nBread\n"
        assert (docs / "created.gmd").read_bytes() == saved and (docs / "created-copy.gmd").read_bytes() == saved + b"Eggs\n"
        assert (docs / "created.gmd").stat().st_mode & 0o077 == 0
        assert (docs / "typed.gmd").read_bytes() == b"<!-- goreemark:0.1 -->\n# abc\n"
        for name in ("created.gmd", "created-copy.gmd", "typed.gmd"):
            (docs / name).unlink()
        assert {f: f.read_bytes() for f in docs.iterdir() if f.is_file()} == before

        prefix = p / "installed"
        out("cmake", "--install", build, "--prefix", prefix)
        files = sorted(str(f.relative_to(prefix)) for f in prefix.rglob("*") if f.is_file())
        entries = [f"share/applications/com.goreecloud.goreemark.{part}.desktop" for part in PROGRAMS]
        icon = "share/icons/hicolor/scalable/apps/com.goreecloud.goreemark.svg"
        assert files == sorted(["bin/goreemark", *(f"bin/{b}" for b, _ in PROGRAMS.values()), *entries, icon]), files
        assert hashlib.sha256((prefix / icon).read_bytes()).hexdigest() == ICON
        assert (prefix / "bin/goreemark").read_bytes() == engine.read_bytes()
        for part, (binary, title) in PROGRAMS.items():
            path = prefix / f"share/applications/com.goreecloud.goreemark.{part}.desktop"
            out("desktop-file-validate", path)
            entry = configparser.ConfigParser(interpolation=None)
            entry.optionxform = str
            entry.read(path)
            entry = entry["Desktop Entry"]
            assert (entry["Exec"], entry["Name"], entry["StartupWMClass"], entry["Icon"]) == (binary, title, title, pathlib.Path(icon).stem)
            # Taking over file types is a separate acceptance gate. See docs/FORMAT-DISCOVERY.md.
            assert "MimeType" not in entry and "NoDisplay" not in entry
        shown = {**clean, "LD_LIBRARY_PATH": str(qt), "HOME": str(p), "XDG_CONFIG_HOME": str(p / "config"), "XDG_DATA_HOME": str(p / "home-data"), "XDG_CACHE_HOME": str(p / "cache")}
        r = subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1280x1024x24 -noreset", sys.executable, "-B", __file__, "--installed", str(prefix), str(docs)], env=shown, timeout=240)
        assert r.returncode == 0
        assert {f: f.read_bytes() for f in docs.iterdir() if f.is_file()} == before
    print("Icon, start screens and menu entries passed; documents unchanged, nothing installed outside the temporary directory")


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--installed":
        installed(pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]))
    elif len(sys.argv) == 3:
        main()
    else:
        sys.exit(__doc__)
