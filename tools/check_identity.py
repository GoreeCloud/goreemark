"""Document identity through assignment, editing, revisions and packaging, using the CLI only."""
import hashlib, json, pathlib, subprocess, sys, tempfile, uuid

binary = pathlib.Path(sys.argv[1]).resolve()


def run(*args, data=b"", ok=True):
    r = subprocess.run([str(binary), *map(str, args)], input=data, capture_output=True, timeout=15)
    if ok:
        assert r.returncode == 0, r.stderr
    else:
        assert r.returncode != 0 and not r.stdout
    return r.stdout


def put(path, data):
    path.write_bytes(data)
    path.chmod(0o600)
    return path


def sha(data): return hashlib.sha256(data).hexdigest()
def identity(path): return run("document-id", path).decode()


with tempfile.TemporaryDirectory(prefix="gmd-identity-") as tmp:
    p = pathlib.Path(tmp).resolve()
    p.chmod(0o700)
    original = "<!-- goreemark:0.1 -->\r\n# Café\r\n".encode()
    plain = put(p / "plain.gmd", original)
    run("document-id", plain, ok=False)
    named = put(p / "named.gmd", run("document-id-assign", plain))
    value = identity(named).removesuffix("\n")
    parsed = uuid.UUID(value)
    assert str(parsed) == value and parsed.version == 4 and parsed.variant == uuid.RFC_4122
    assert plain.read_bytes() == original and run("document-id-remove", named) == original
    assert run("render", named) == run("render", plain) and value.encode() not in run("inspect", named)
    run("document-id-assign", named, ok=False)
    run("document-id-remove", plain, ok=False)
    run("document-id-renew", plain, ok=False)
    copy = put(p / "copy.gmd", run("document-id-renew", named))
    assert identity(copy) != identity(named)
    assert copy.read_bytes().replace(identity(copy).strip().encode(), value.encode()) == named.read_bytes()
    assert len({run("document-id-assign", plain) for _ in range(50)}) == 50

    # identity follows the source through revisions, comparison, restoration and packaging
    def snapshot(source, name, text):
        draft = source.read_bytes().replace(b"\r\n", b"\n").replace("Café".encode(), text)
        run("editor-revision-snapshot", source, sha(source.read_bytes()), p / name, data=draft)
        return p / name
    a, b = snapshot(named, "a.gmdrev", b"One"), snapshot(named, "b.gmdrev", b"Two")
    other, none = snapshot(copy, "other.gmdrev", b"One"), snapshot(plain, "none.gmdrev", b"One")
    assert json.loads(run("editor-revision-inspect", a))["document_id"] == value
    assert json.loads(run("editor-revision-inspect", none))["document_id"] is None
    for command in ("editor-revision-compare", "editor-revision-diff"):
        for right, expected in ((b, True), (other, False), (none, None)):
            assert json.loads(run(command, a, right))["same_document"] is expected
        assert json.loads(run(command, none, none))["same_document"] is None
    restored = p / "restored.gmd"
    run("editor-revision-restore", a, json.loads(run("editor-revision-inspect", a))["revision"], restored)
    assert identity(restored) == identity(named)
    package = put(p / "named.gmdx", run("pack", named))
    assert run("package-get", package, "document.gmd") == named.read_bytes()

    # edits cannot silently change, drop or add an identity
    draft = named.read_bytes().replace(b"\r\n", b"\n")
    for bad in (draft.replace(value.encode(), identity(copy).strip().encode()), original.replace(b"\r\n", b"\n")):
        run("editor-revision-snapshot", named, sha(named.read_bytes()), p / "bad.gmdrev", data=bad, ok=False)
    run("editor-revision-snapshot", plain, sha(original), p / "bad.gmdrev", data=draft, ok=False)
    assert not (p / "bad.gmdrev").exists()
    # guarded new copies for the editor: exact change, no overwrite, stale source refused
    def save(source, change, dest, expected=None, ok=True):
        r = run("editor-identity-copy", source, expected or sha(source.read_bytes()), p / dest, change, ok=ok)
        return json.loads(r) if ok else None
    before = {f: f.read_bytes() for f in (plain, named)}
    reply = save(plain, "assign", "saved-id.gmd")
    saved = p / "saved-id.gmd"
    assert reply["document_id"] == identity(saved).strip() and reply["revision"] == sha(saved.read_bytes())
    assert run("document-id-remove", saved) == original and saved.stat().st_mode & 0o777 == 0o600
    assert save(named, "renew", "saved-new.gmd")["document_id"] not in (None, value)
    assert save(named, "remove", "saved-none.gmd")["document_id"] is None
    assert (p / "saved-none.gmd").read_bytes() == original
    assert json.loads(run("editor-open", named))["document_id"] == value and json.loads(run("editor-open", plain))["document_id"] is None
    for source, change, dest, expected in ((named, "assign", "no.gmd", None), (plain, "renew", "no.gmd", None), (plain, "remove", "no.gmd", None),
                                           (plain, "other", "no.gmd", None), (plain, "assign", "no.txt", None), (plain, "assign", "no.gmd", "0" * 64),
                                           (plain, "assign", "saved-id.gmd", None), (plain, "assign", "plain.gmd", None)):
        save(source, change, dest, expected, ok=False)
    assert not (p / "no.gmd").exists() and not list(p.glob(".goreemark-stage-*"))
    assert all(f.read_bytes() == data for f, data in before.items())
    markdown = put(p / "note.md", b"# Note\n")
    run("document-id-assign", markdown, ok=False)
print("Document identity: random UUID, exact removal, revision continuity, edit protection and no-output denial passed")
