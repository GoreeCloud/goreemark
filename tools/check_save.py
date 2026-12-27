"""Ordinary save through the command line: independent readback, refusals and real kills.

Usage: python3 tools/check_save.py ENGINE
"""
import hashlib, json, os, pathlib, random, shutil, stat, subprocess, sys, tempfile, time

engine = pathlib.Path(sys.argv[1]).resolve()
OLD = b"<!-- goreemark:0.1 -->\n# Original\n"
NEW = OLD + b"\nNew text\n"
OTHER = OLD + b"\nOther program\n"


def sha(data): return hashlib.sha256(data).hexdigest()


def run(*args, data=b"", ok=True, prefix=()):
    r = subprocess.run([*prefix, str(engine), *map(str, args)], input=data, capture_output=True, timeout=30)
    if not ok:
        assert r.returncode != 0 and not r.stdout, r
        return None
    assert r.returncode == 0, r.stderr
    return json.loads(r.stdout)


def arguments(path, store, base, over, keep="keep"):
    crlf = b"\r\n" in base
    text = base.replace(b"\r\n", b"\n")
    return text, ["editor-save", path, sha(base), "CRLF" if crlf else "LF", len(text), sha(over), keep, store]


def save(path, store, base, draft, over=None, keep="keep", **more):
    text, args = arguments(path, store, base, over or base, keep)
    return run(*args, data=text + draft, **more)


def earlier(path, store):
    folder = store / sha(str(path).encode())
    found = sorted(folder.glob("*.gmd")) if folder.is_dir() else []
    assert all(f.stem.split("-")[2] == sha(f.read_bytes()) for f in found)
    return [f.read_bytes() for f in found]


with tempfile.TemporaryDirectory(prefix="gmd-save-") as tmp:
    root = pathlib.Path(tmp).resolve()
    docs, store = root / "docs", root / "data/earlier"
    docs.mkdir()
    file = docs / "a.gmd"
    for base, new in ((OLD, NEW), (OLD.replace(b"\n", b"\r\n"), NEW.replace(b"\n", b"\r\n"))):
        shutil.rmtree(root / "data", ignore_errors=True)
        file.write_bytes(base)
        file.chmod(0o644)
        reply = save(file, store, base, NEW)
        assert reply["saved"] and reply["kept"] and reply["revision"] == sha(new) and reply["previous_revision"] == sha(base)
        assert file.read_bytes() == new and stat.S_IMODE(file.stat().st_mode) == 0o644 and earlier(file, store) == [base]
        assert stat.S_IMODE(store.stat().st_mode) == 0o700
    file.write_bytes(OTHER)
    reply = save(file, store, OLD, NEW)
    assert reply == {"version": 1, "saved": False, "state": "changed", "revision": sha(OTHER), "modified": reply["modified"]}
    assert file.read_bytes() == OTHER
    d = run("editor-compare-file", file, data=NEW)
    assert [(r["kind"], r["text"]) for r in d["difference"]["rows"]] == [("removed", "Other program"), ("added", "New text")]
    assert save(file, store, OLD, NEW, over=OTHER, keep="forget")["kept"] and earlier(file, store)[-1] == OTHER

    # The list, one text, a copy of it, and deleting all of them.
    listed = run("editor-earlier-list", file, store, data=NEW)["entries"]
    assert [e["revision"] for e in listed] == [sha(t) for t in reversed(earlier(file, store))] and listed[0]["changed"] == 1
    one = run("editor-earlier-open", file, store, listed[0]["id"], data=NEW)
    assert one["source"].encode() == OTHER
    copy = docs / "copy.gmd"
    run("editor-earlier-copy", file, store, listed[0]["id"], copy)
    assert copy.read_bytes() == OTHER
    run("editor-earlier-copy", file, store, listed[0]["id"], copy, ok=False)
    for bad in ("../document.json", "x", "000001-1-" + "0" * 64 + ".gmd"):
        run("editor-earlier-open", file, store, bad, data=NEW, ok=False)
    assert run("editor-earlier-clear", file, store)["removed"] == len(listed) and earlier(file, store) == [] and file.read_bytes() == NEW

    # Requests that are not what they say they are.
    text, good = arguments(file, store, NEW, NEW)
    draft = NEW + b"More\n"
    for change in ({2: "0" * 64}, {3: "CR"}, {4: len(text) + 1}, {4: -1}, {4: 10**9}, {5: "x"}, {6: "maybe"}, {7: "relative"}, {1: "a.gmd"}):
        args = list(good)
        for k, v in change.items():
            args[k] = v
        run(*args, data=text + draft, ok=False)
    run(*good, data=text + b"no header\n", ok=False)
    run(*good, data=text + draft + b"x" * 262144, ok=False)
    run(*good[:-1], data=text + draft, ok=False)
    assert file.read_bytes() == NEW and not [f for f in docs.iterdir() if f.name.startswith(".")]
    assert run("editor-check", *good[2:5], data=text + draft)["document"]["blocks"]
    target = docs / "b.gmd"
    assert run("editor-save-copy", *good[2:5], target, data=text + draft)["revision"] == sha(draft) and target.read_bytes() == draft
    run("editor-save-copy", *good[2:5], target, data=text + NEW, ok=False)
    assert target.read_bytes() == draft

    # Kill the real program at any moment. The file is always one whole text, and none is lost.
    seen = {"old": 0, "new": 0, "asked": 0}
    for turn in range(80):
        shutil.rmtree(root / "data", ignore_errors=True)
        file.write_bytes(OLD)
        text, args = arguments(file, store, OLD, OLD)
        p = subprocess.Popen([str(engine), *map(str, args)], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        p.stdin.write(text + NEW)
        p.stdin.close()
        time.sleep(random.choice((.03, .1, .3)) * random.random())
        p.kill()
        p.wait()
        here = file.read_bytes()
        assert here in (OLD, NEW)
        opened = run("editor-begin", file, store)
        assert opened["source"].encode() == here and opened["file"]["saveable"]
        if opened["unfinished"]:
            seen["asked"] += 1
            assert here == OLD and opened["unfinished"]["revision"] == sha(NEW)
            choice = random.choice(("newer", "file"))
            assert run("editor-finish-save", file, store, choice, sha(OLD), sha(NEW))["saved"]
            assert (file.read_bytes(), earlier(file, store)[-1]) == ((NEW, OLD) if choice == "newer" else (OLD, NEW))
        elif here == NEW:
            seen["new"] += 1
            assert earlier(file, store) == [OLD]
        else:
            seen["old"] += 1
        assert not [f for f in docs.iterdir() if f.name.startswith(".")]
        assert save(file, store, file.read_bytes(), OTHER)["saved"]
    print("Killed 80 times:", seen)

    # A disk that is really full, where this computer allows a small private one.
    small = root / "small"
    small.mkdir()
    script = ('mount -t tmpfs -o size=64k tmpfs "$1" && cp "$2" "$1/a.gmd" && dd if=/dev/zero of="$1/fill" bs=1k 2>/dev/null; '
              'shift 2; "$@"; code=$?; cat "$0/a.gmd" >&2; exit $code')
    prefix = ["unshare", "--user", "--map-root-user", "--mount", "sh", "-c", script, str(small), str(small), str(file)]
    file.write_bytes(OLD)
    if subprocess.run(["unshare", "--user", "--map-root-user", "--mount", "mount", "-t", "tmpfs", "tmpfs", str(small)], capture_output=True).returncode == 0:
        text, args = arguments(small / "a.gmd", root / "elsewhere", OLD, OLD)
        r = subprocess.run([*prefix, str(engine), *map(str, args)], input=text + NEW, capture_output=True, timeout=30)
        assert json.loads(r.stdout) == {"version": 1, "saved": False, "state": "failed", "reason": "full"} and r.stderr.endswith(OLD), r
        print("A full disk left the file unchanged")
    else:
        print("A really full disk was not tried: this computer does not allow a private one")
print("Ordinary save: exact readback, rights, conflicts, refusals, earlier texts and kills passed")
