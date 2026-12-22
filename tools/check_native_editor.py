"""Native editor, history, encrypted history, interrupted-save and automatic recovery scenarios.

Usage: python3 tools/check_native_editor.py ENGINE QT_EDITOR_TEST_BINARY AGE_KEYGEN
Disposable synthetic fixtures only. Results are read back separately through the CLI.
"""
import hashlib, json, os, pathlib, subprocess, sys, tempfile

if len(sys.argv) != 4:
    sys.exit(__doc__)
engine, native, keygen = (pathlib.Path(p).resolve() for p in sys.argv[1:])
tests = pathlib.Path(__file__).resolve().parent.parent / "native/tests"
HEADER = b"<!-- goreemark:0.1 -->\n"
ORIGINAL = HEADER + b"# Original\n"
UPDATED = HEADER + b"# Updated\n"


def crlf(data): return data.replace(b"\n", b"\r\n")
def sha(data): return hashlib.sha256(data).hexdigest()


def put(path, data):
    path.write_bytes(data)
    path.chmod(0o600)
    return path


def run(*args, data=b""):
    r = subprocess.run([str(engine), *map(str, args)], input=data, capture_output=True, timeout=30)
    assert r.returncode == 0, r.stderr
    return json.loads(r.stdout)


def key(path):
    subprocess.run([str(keygen), "-o", str(path)], check=True, capture_output=True)
    path.chmod(0o600)
    return path, subprocess.check_output([str(keygen), "-y", str(path)]).decode().strip()


def qt(name, document, binary=None, **env):
    values = {k: v for k, v in os.environ.items() if not k.startswith("GMD_")}
    values.update({"GMD_ENGINE": str(binary or engine), "GMD_DOCUMENT": str(document), "QT_QUICK_BACKEND": "software"})
    values.update({k: str(v) for k, v in env.items()})
    r = subprocess.run(["xvfb-run", "-a", str(native), "-input", str(tests / name), "-o", "-,txt"],
                       env=values, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
    text = r.stdout.decode(errors="replace")
    totals = [line for line in text.splitlines() if line.startswith("Totals:")]
    assert r.returncode == 0 and len(totals) == 1 and " 0 failed, 0 skipped" in totals[0], text
    print(name, totals[0])


def scenario(function):
    with tempfile.TemporaryDirectory(prefix="gmd-native-editor-") as tmp:
        p = pathlib.Path(tmp).resolve()
        p.chmod(0o700)
        function(p)
        assert not [f for f in p.rglob(".goreemark-stage-*") if f.name not in kept]


kept = set()


def editor(p, line):
    source = put(p / "source.gmd", line(ORIGINAL))
    identity, recipient = key(p / "identity")
    wrong_identity, _ = key(p / "wrong")
    other = sha(b"different source")
    run("editor-checkpoint", other, p / "other.gmdrecover", data=UPDATED)
    run("editor-checkpoint-encrypted", other, p / "other.gmdrecover.age", recipient, data=UPDATED)
    qt("tst_editor.qml", source, GMD_COPY=p / "copy.gmd", GMD_RECOVERY=p / "draft.gmdrecover",
       GMD_WRONG_RECOVERY=p / "other.gmdrecover", GMD_ENCRYPTED_RECOVERY=p / "draft.gmdrecover.age",
       GMD_RECIPIENT=recipient, GMD_IDENTITY=identity, GMD_WRONG_IDENTITY=wrong_identity,
       GMD_BAD_ENCRYPTED=put(p / "bad.gmdrecover.age", b"bad"), GMD_WRONG_ENCRYPTED=p / "other.gmdrecover.age",
       GMD_SNAPSHOT=p / "draft.gmdrev")
    assert source.read_bytes() == line(ORIGINAL)
    assert (p / "copy.gmd").read_bytes() == line(ORIGINAL + b"\nx")
    plain = run("editor-recover", p / "draft.gmdrecover")
    sealed = run("editor-recover-encrypted", p / "draft.gmdrecover.age", identity)
    assert plain["source"] == sealed["source"] and plain["source"].startswith("invalid ")
    assert b"Original" not in (p / "draft.gmdrecover.age").read_bytes()


def history(p):
    source = put(p / "source.gmd", crlf(ORIGINAL))
    revision = sha(source.read_bytes())
    big = HEADER + b"".join(b"line %d\n" % i for i in range(4000))
    for name, draft in (("left", ORIGINAL), ("right", UPDATED), ("big", big)):
        run("editor-revision-snapshot", source, revision, p / f"{name}.gmdrev", data=draft)
    before = {f: f.read_bytes() for f in p.iterdir()}
    qt("tst_history.qml", source, GMD_HISTORY_LEFT=p / "left.gmdrev", GMD_HISTORY_RIGHT=p / "right.gmdrev",
       GMD_HISTORY_BIG=p / "big.gmdrev", GMD_HISTORY_RESTORE=p / "restored.gmd",
       GMD_HISTORY_BAD=put(p / "bad.gmdrev", b"bad"))
    assert (p / "restored.gmd").read_bytes() == crlf(ORIGINAL)
    assert all(f.read_bytes() == data for f, data in before.items())


def private_history(p):
    # these records carry a document identity; the plaintext history scenario has none
    named = lambda data: data.replace(HEADER, HEADER + b"<!-- gmd:meta\nid: 0f8fad5b-d9cb-469f-a165-70867728950e\n-->\n")
    source = put(p / "source.gmd", crlf(named(ORIGINAL)))
    revision = sha(source.read_bytes())
    identity, recipient = key(p / "identity")
    other, other_recipient = key(p / "other")
    for name, draft, to in (("left", ORIGINAL, recipient), ("right", UPDATED, other_recipient)):
        run("editor-revision-snapshot-encrypted", source, revision, p / f"{name}.gmdrev.age", to, data=named(draft))
    before = {f: f.read_bytes() for f in p.iterdir()}
    qt("tst_private_history.qml", source, GMD_PRIVATE_LEFT=p / "left.gmdrev.age", GMD_PRIVATE_RIGHT=p / "right.gmdrev.age",
       GMD_PRIVATE_SNAPSHOT=p / "draft.gmdrev.age", GMD_PRIVATE_EXPORT=p / "export.gmd",
       GMD_IDENTITY=identity, GMD_OTHER_IDENTITY=other, GMD_RECIPIENT=recipient,
       GMD_DOCUMENT_ID="0f8fad5b-d9cb-469f-a165-70867728950e")
    assert (p / "export.gmd").read_bytes() == crlf(named(ORIGINAL))
    info = run("editor-revision-inspect-encrypted", p / "draft.gmdrev.age", identity)
    assert info["revision"] == sha(crlf(named(ORIGINAL) + b"\nunsaved text")) and info["parent"] == revision
    assert all(f.read_bytes() == data for f, data in before.items())


def signed_history(p):
    source = put(p / "source.gmd", crlf(ORIGINAL))
    revision = sha(source.read_bytes())
    for name, draft in (("left", ORIGINAL), ("right", UPDATED)):
        run("editor-revision-snapshot", source, revision, p / f"{name}.gmdrev", data=draft)
    env = {k: v for k, v in os.environ.items() if not k.startswith("SSH_A")}
    for name in ("signer", "wrong"):
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", name, "-f", str(p / name)], check=True, env=env)
    subprocess.run(["ssh-keygen", "-q", "-Y", "sign", "-f", str(p / "signer"), "-n", "goreemark-gmdrev-v1", "-O", "hashalg=sha512", str(p / "left.gmdrev")],
                   check=True, env=env, stderr=subprocess.DEVNULL)
    # forwards to the real engine except for one valid but unsigned reply to a signed request
    reply = put(p / "unsigned.json", json.dumps(run("editor-revision-inspect", p / "left.gmdrev")).encode())
    confused = put(p / "confused.sig", b"x")
    shim = put(p / "engine", f'#!/bin/sh\nif [ "$3" = "{confused}" ];then exec /bin/cat "{reply}";fi\nexec "{engine}" "$@"\n'.encode())
    shim.chmod(0o700)
    before = {f: f.read_bytes() for f in p.iterdir()}
    qt("tst_signed_history.qml", source, shim, GMD_SIGNED_RECORD=p / "left.gmdrev", GMD_SIGNED_OTHER=p / "right.gmdrev",
       GMD_SIGNATURE=p / "left.gmdrev.sig", GMD_TRUSTED_KEY=p / "signer.pub", GMD_WRONG_KEY=p / "wrong.pub", GMD_CONFUSED_SIGNATURE=confused)
    assert {f: f.read_bytes() for f in p.iterdir()} == before


def signed_chain(p):
    versions = [crlf(HEADER + b"# Version %d\n" % i) for i in range(5)]
    env = {k: v for k, v in os.environ.items() if not k.startswith("SSH_A")}
    for name in ("alice", "bob"):
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", name, "-f", str(p / name)], check=True, env=env)
    source = put(p / "source.gmd", versions[0])
    for i, name in ((1, "alice"), (2, "bob"), (3, "alice")):
        saved = put(p / f"v{i - 1}.gmd", versions[i - 1])
        record = p / f"r{i}.gmdrev"
        run("editor-revision-snapshot", saved, sha(versions[i - 1]), record, data=versions[i].replace(b"\r\n", b"\n"))
        subprocess.run(["ssh-keygen", "-q", "-Y", "sign", "-f", str(p / name), "-n", "goreemark-gmdrev-v1", "-O", "hashalg=sha512", str(record)],
                       check=True, env=env, stderr=subprocess.DEVNULL)
    # forwards to the real engine except for one valid reply that covers fewer records than requested
    short = put(p / "short.json", json.dumps(run("editor-revision-verify-history", p / "r1.gmdrev", p / "r1.gmdrev.sig", p / "alice.pub")).encode())
    confused = put(p / "confused.sig", b"x")
    shim = put(p / "engine", f'#!/bin/sh\ncase "$*" in *"{confused}"*) exec /bin/cat "{short}";; esac\nexec "{engine}" "$@"\n'.encode())
    shim.chmod(0o700)
    before = {f: f.read_bytes() for f in p.iterdir()}
    qt("tst_signed_chain.qml", source, shim, GMD_CHAIN=p, GMD_TRUSTED_KEY=p / "alice.pub", GMD_OTHER_KEY=p / "bob.pub", GMD_CONFUSED_SIGNATURE=confused)
    assert {f: f.read_bytes() for f in p.iterdir()} == before


def identity_copies(p, line):
    source = put(p / "source.gmd", line(ORIGINAL))
    qt("tst_identity.qml", source, GMD_ID_DIRECTORY=p)
    assert source.read_bytes() == line(ORIGINAL)
    show = lambda f: subprocess.run([str(engine), "document-id", str(f)], check=True, capture_output=True).stdout.strip()
    first = show(p / "assigned.gmd")
    expected = line(HEADER + b"<!-- gmd:meta\nid: " + first + b"\n-->\n# Original\n")
    assert (p / "assigned.gmd").read_bytes() == expected and (p / "assigned.gmd").stat().st_mode & 0o777 == 0o600
    named = p / "assigned.gmd"
    qt("tst_identity.qml", named, GMD_ID_DIRECTORY=p)
    second = show(p / "renewed.gmd")
    assert second != first and (p / "renewed.gmd").read_bytes() == expected.replace(first, second)
    assert (p / "removed.gmd").read_bytes() == line(ORIGINAL) and named.read_bytes() == expected


def transaction(p):
    source = put(p / "source.gmd", crlf(ORIGINAL))
    for name in ("open", "post"):
        put(p / f"{name}.gmd", crlf(ORIGINAL))
        run("editor-replace-local-with-receipt", p / f"{name}.gmd", sha(crlf(ORIGINAL)), p / f"{name}-backup.gmd",
            p / f"{name}.gmdtxn", data=UPDATED)
    stage = p / run("editor-read-save-receipt", p / "open.gmdtxn")["intent"]["stage"]
    kept.add(put(stage, crlf(UPDATED)).name)  # synthetic residue of an interrupted save
    before = {f: f.read_bytes() for f in p.iterdir()}
    qt("tst_transaction.qml", source, GMD_TXN_RECEIPT=p / "open.gmdtxn", GMD_TXN_POST=p / "post.gmdtxn",
       GMD_TXN_STAGE=stage, GMD_TXN_COPY=p / "recovered.gmd", GMD_TXN_BAD=put(p / "bad.gmdtxn", b"bad"))
    assert (p / "recovered.gmd").read_bytes() == crlf(UPDATED)
    assert all(f.read_bytes() == data for f, data in before.items())


def automatic(p):
    source = put(p / "source.gmd", crlf(ORIGINAL))
    identity, recipient = key(p / "identity")
    for name in ("copies", "denied"):
        (p / name).mkdir(mode=0o700)
    qt("tst_automatic.qml", source, GMD_AUTO_DIRECTORY=p / "copies", GMD_AUTO_FAILURE_DIRECTORY=p / "denied",
       GMD_RECIPIENT=recipient)
    copies = list((p / "copies").iterdir())
    drafts = {run("editor-recover-encrypted", f, identity)["source"] for f in copies}
    assert len(copies) == len(drafts) == 16 and all("first draft" in d for d in drafts)
    assert not list((p / "denied").iterdir()) and source.read_bytes() == crlf(ORIGINAL)


scenario(lambda p: editor(p, bytes))
scenario(lambda p: editor(p, crlf))
scenario(lambda p: identity_copies(p, bytes))
scenario(lambda p: identity_copies(p, crlf))
for case in (history, private_history, signed_history, signed_chain, transaction, automatic):
    scenario(case)
print("Native editor scenarios: separate CLI readback, sources and records preserved")
