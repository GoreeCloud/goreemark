"""Ordinary Save in the native editor: the same file, earlier texts, other programs, failures and stops.

Usage: python3 tools/check_native_save.py ENGINE QT_EDITOR_TEST_BINARY
Disposable synthetic fixtures only. Every file is read back here, not by the editor.
"""
import hashlib, json, os, pathlib, shlex, stat, subprocess, sys, tempfile

if len(sys.argv) != 3:
    sys.exit(__doc__)
engine, native = (pathlib.Path(p).resolve() for p in sys.argv[1:])
suite = pathlib.Path(__file__).resolve().parent.parent / "native/tests/tst_save.qml"
OLD = "<!-- goreemark:0.1 -->\n# Original\n"
OTHER = "<!-- goreemark:0.1 -->\n# Original\n\nOther program\n"
FIRST = OLD + "\nFirst edit\n"
SECOND = FIRST + "Second edit\n"


def sha(data): return hashlib.sha256(data).hexdigest()


class Case:
    def __init__(self, root, name, line="\n", shim=None):
        self.name, self.line = name, line
        self.dir = root / f"{name}-{'crlf' if line != chr(10) else 'lf'}"
        (self.dir / "docs").mkdir(parents=True)
        self.file, self.copy = self.dir / "docs/source.gmd", self.dir / "docs/copy.gmd"
        self.file.write_bytes(self.text(OLD))
        self.file.chmod(0o640)
        self.engine = engine
        if shim:
            # The real engine, with one thing going wrong around it.
            self.engine = self.dir / "engine"
            once = shlex.quote(str(self.dir / "once"))
            self.engine.write_text(f"#!/bin/sh\nreal={shlex.quote(str(engine))}\nonce={once}\nfile={shlex.quote(str(self.file))}\n{shim}\nexec \"$real\" \"$@\"\n")
            self.engine.chmod(0o700)

    def text(self, s): return s.replace("\n", self.line).encode()

    def shelf(self): return self.dir / "data/goreemark/earlier" / sha(str(self.file).encode())

    def earlier(self):
        """The kept texts, oldest first. Each name carries the digest of its content."""
        found = sorted(self.shelf().glob("*.gmd")) if self.shelf().is_dir() else []
        assert all(f.stem.split("-")[2] == sha(f.read_bytes()) and stat.S_IMODE(f.stat().st_mode) == 0o600 for f in found)
        assert not found or stat.S_IMODE(self.shelf().stat().st_mode) == 0o700
        return [f.read_bytes() for f in found]

    def run(self, **env):
        values = {k: v for k, v in os.environ.items() if not k.startswith("GMD_")}
        values.update({"GMD_ENGINE": str(self.engine), "GMD_DOCUMENT": str(self.file), "GMD_DATA": str(self.dir / "data"),
                       "GMD_COPY": str(self.copy), "GMD_SAVE_CASE": self.name, "QT_QUICK_BACKEND": "software", **env})
        r = subprocess.run(["xvfb-run", "-a", str(native), "-input", str(suite), "-o", "-,txt"], env=values,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
        text = r.stdout.decode(errors="replace")
        totals = [t for t in text.splitlines() if t.startswith("Totals:")]
        assert r.returncode == 0 and len(totals) == 1 and " 0 failed, 0 skipped" in totals[0], text
        # Nothing of a save stays beside the document.
        assert not [f.name for f in (self.dir / "docs").iterdir() if f.name.startswith(".")]
        print(self.dir.name, totals[0])
        return self

    def holds(self, text, earlier, mode=0o640):
        assert self.file.read_bytes() == self.text(text), self.file.read_bytes()
        assert stat.S_IMODE(self.file.stat().st_mode) == mode
        assert self.earlier() == [self.text(t) for t in earlier], self.earlier()


ONCE = 'if [ "$1" = editor-save ] && [ ! -e "$once" ]; then : > "$once"\n'
FULL = ONCE + ' /bin/cat > /dev/null; echo \'{"version":1,"saved":false,"state":"failed","reason":"full"}\'; exit 0\nfi'
CHANGED = ONCE + f" printf '%s' {shlex.quote(OTHER)} > \"$file\"\nfi"

with tempfile.TemporaryDirectory(prefix="gmd-native-save-") as tmp:
    root = pathlib.Path(tmp).resolve()
    THIRD = SECOND + "Third edit\n"
    for line in ("\n", "\r\n"):
        c = Case(root, "plain", line).run(GMD_SAVE_DELETE="1" if line == "\n" else "")
        c.holds(THIRD, [] if line == "\n" else [OLD, FIRST])
        assert c.copy.read_bytes() == c.text(FIRST)
    Case(root, "lost", shim=ONCE + ' "$real" "$@" > /dev/null; exit 1\nfi').run().holds(FIRST, [OLD])
    Case(root, "full", shim=FULL).run().holds(SECOND, [OLD])
    Case(root, "closing", shim=FULL).run().holds(FIRST, [OLD])
    Case(root, "changed-replace", shim=CHANGED).run().holds(FIRST, [OTHER])
    twice = CHANGED + '\nif [ "$1" = editor-save ] && [ -e "$once" ] && [ ! -e "$once.2" ]; then\n if [ -e "$once.1" ]; then : > "$once.2"; echo "And again" >> "$file"; else : > "$once.1"; fi\nfi'
    Case(root, "changed-twice", shim=twice).run().holds(FIRST, [OTHER + "And again\n"])
    c = Case(root, "changed-copy", shim=CHANGED).run()
    c.holds(OTHER, [])
    assert c.copy.read_bytes() == c.text(SECOND)
    c = Case(root, "denied")
    c.file.chmod(0o440)
    c.run().holds(OLD, [], 0o440)
    assert c.copy.read_bytes() == c.text(FIRST)
    # A save that was stopped after the new text was complete.
    for answer in ("newer", "file"):
        c = Case(root, "unfinished-" + answer)
        newer, stage = c.text(OLD + "\nNewer\n"), ".goreemark-save-0123456789abcdef"
        (c.dir / "docs" / stage).write_bytes(newer)
        (c.dir / "docs" / stage).chmod(0o600)
        c.shelf().mkdir(parents=True, mode=0o700)
        c.shelf().parent.chmod(0o700)
        journal = {"version": 1, "kind": "goreemark-unfinished-save", "path": str(c.file), "stage": stage,
                   "before": sha(c.text(OLD)), "after": sha(newer), "started": 1798282320000}
        (c.shelf() / "unfinished.json").write_text(json.dumps(journal))
        (c.shelf() / "unfinished.json").chmod(0o600)
        c.run()
        c.holds(OLD + "\nNewer\nAfter\n" if answer == "newer" else OLD, [OLD, OLD + "\nNewer\n"] if answer == "newer" else [OLD + "\nNewer\n"])
        assert not (c.shelf() / "unfinished.json").exists()
print("Ordinary Save: same file, rights, line endings, earlier texts, other programs, failures and stops read back exactly")
