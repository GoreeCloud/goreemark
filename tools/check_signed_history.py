"""Signed revision history using signatures made and separately checked by OpenSSH."""
import hashlib, json, os, pathlib, subprocess, sys, tempfile

binary = pathlib.Path(sys.argv[1]).resolve()
env = {k: v for k, v in os.environ.items() if not k.startswith("SSH_A")}
NAMESPACE = "goreemark-gmdrev-v1"


def run(*args, data=b"", ok=True):
    r = subprocess.run([str(binary), *map(str, args)], input=data, capture_output=True, timeout=30)
    if ok:
        assert r.returncode == 0, r.stderr
        return json.loads(r.stdout)
    assert r.returncode != 0 and not r.stdout, r.stdout


def ssh(*args, data=None):
    return subprocess.run(["ssh-keygen", *map(str, args)], input=data, capture_output=True, check=True, env=env, timeout=30).stdout


def put(path, data):
    path.write_bytes(data)
    path.chmod(0o600)
    return path


def sha(data): return hashlib.sha256(data).hexdigest()
def canonical(v): return json.dumps(v, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


with tempfile.TemporaryDirectory(prefix="gmd-signed-history-") as tmp:
    p = pathlib.Path(tmp).resolve()
    p.chmod(0o700)
    keys = {}
    for name, kind in (("alice", "ed25519"), ("bob", "ed25519"), ("ecdsa", "ecdsa")):
        ssh("-q", "-t", kind, "-N", "", "-C", name, "-f", p / name)
        keys[name] = p / f"{name}.pub"
    fingerprint = {n: ssh("-lf", k).split()[1].decode() for n, k in keys.items()}

    def sign(record, key="alice", namespace=NAMESPACE, algorithm="sha512", tag=""):
        return put(p / f"{record.name}.{key}{tag}.sig", ssh("-Y", "sign", "-f", p / key, "-n", namespace, "-O", f"hashalg={algorithm}", data=record.read_bytes()))

    # three saved versions, each recorded against the version before it
    header = "<!-- goreemark:0.1 -->\r\n<!-- gmd:meta\r\nid: 0f8fad5b-d9cb-469f-a165-70867728950e\r\n-->\r\n"
    versions = [(header + f"# Café {i}\r\n").encode() for i in range(4)]
    records = []
    for i in range(1, 4):
        source = put(p / f"v{i - 1}.gmd", versions[i - 1])
        record = p / f"r{i}.gmdrev"
        run("editor-revision-snapshot", source, sha(versions[i - 1]), record, data=versions[i].replace(b"\r\n", b"\n"))
        records.append(record)
    signers = ["alice", "bob", "alice"]
    signatures = [sign(r, s) for r, s in zip(records, signers)]
    allowed = put(p / "allowed", b"".join(n.encode() + b" " + keys[n].read_bytes() for n in ("alice", "bob")))
    for record, signature, signer in zip(records, signatures, signers):
        ssh("-Y", "verify", "-f", allowed, "-I", signer, "-n", NAMESPACE, "-s", signature, data=record.read_bytes())

    def one(record=records[0], signature=signatures[0], key=keys["alice"], ok=True):
        return run("editor-revision-inspect-signed", record, signature, key, ok=ok)
    single = one()
    plain = run("editor-revision-inspect", records[0])
    assert single["signature_verified"] and single["signer"] == fingerprint["alice"] and not single["ancestry_verified"]
    assert {k: single[k] for k in plain} == plain and "signer" not in plain

    triples = [(r, s, keys[k]) for r, s, k in zip(records, signatures, signers)]

    def history(items, ok=True):
        return run("editor-revision-verify-history", *[x for t in items for x in t], ok=ok)
    result = history(triples)
    assert result["signatures_verified"] and result["links_verified"] and result["count"] == 3
    assert not result["completeness_verified"] and not result["time_verified"]
    assert [e["signer"] for e in result["entries"]] == [fingerprint[s] for s in signers]
    assert [e["revision"] for e in result["entries"]] == [sha(v) for v in versions[1:]]
    assert [e["parent"] for e in result["entries"]] == [sha(v) for v in versions[:3]]
    assert history(triples[1:])["count"] == 2 and history(triples[:1])["count"] == 1

    # order, gaps, repeats, wrong keys and unsigned records are refused
    history(triples[::-1], ok=False)
    history([triples[0], triples[2]], ok=False)
    history([triples[0], triples[0]], ok=False)
    history([triples[0], (records[1], signatures[1], keys["alice"])], ok=False)
    history([triples[0], (records[1], signatures[0], keys["alice"])], ok=False)
    run("editor-revision-verify-history", *triples[0][:2], ok=False)
    run("editor-revision-verify-history", *[x for t in triples * 11 for x in t], ok=False)
    one(key=keys["bob"], ok=False)
    one(record=records[1], ok=False)
    one(signature=p / "missing.sig", ok=False)

    # a valid signature for another purpose, hash or algorithm is not accepted
    for bad in (sign(records[0], namespace="goreemark-gmdx-v1", tag="-pkg"), sign(records[0], namespace="file", tag="-file"),
                sign(records[0], algorithm="sha256", tag="-256")):
        one(signature=bad, ok=False)
    one(signature=sign(records[0], "ecdsa"), key=keys["ecdsa"], ok=False)
    package = put(p / "doc.gmdx", subprocess.run([str(binary), "pack", str(p / "v0.gmd")], capture_output=True, check=True).stdout)
    crossed = sign(package, namespace=NAMESPACE, tag="-rev")
    r = subprocess.run([str(binary), "package-auth-verify", str(package), str(crossed), str(keys["alice"])], capture_output=True)
    assert r.returncode != 0 and not r.stdout

    # changed records fail, even when internally consistent; so do malformed signed ones
    value = json.loads(records[0].read_bytes())
    value.pop("record_sha256")
    value["parent"] = "0" * 64
    value["record_sha256"] = sha(canonical(value))
    forged = put(p / "forged.gmdrev", canonical(value))
    assert run("editor-revision-inspect", forged)["parent"] == "0" * 64
    one(record=forged, ok=False)
    loose = put(p / "loose.gmdrev", records[0].read_bytes() + b"\n")
    one(record=loose, signature=sign(loose), ok=False)
    raw = signatures[0].read_bytes()
    for i, data in enumerate((raw[:-40], raw + raw, raw.replace(b"SSH SIGNATURE", b"PGP SIGNATURE"), b"", b"x" * 5000)):
        one(signature=put(p / f"bad{i}.sig", data), ok=False)
    link = p / "link.gmdrev"
    link.symlink_to(records[0])
    one(record=link, ok=False)

    # linked and signed records that name different documents are refused
    value = json.loads(records[1].read_bytes())
    value.pop("record_sha256")
    value["source"] = value["source"].replace("0f8fad5b", "1f8fad5b")
    value["revision"] = sha(value["source"].encode())
    value["record_sha256"] = sha(canonical(value))
    mixed = put(p / "mixed.gmdrev", canonical(value))
    history([triples[0], (mixed, sign(mixed), keys["alice"])], ok=False)
    assert run("editor-revision-inspect", mixed)["document_id"].startswith("1f8fad5b")
print("Signed history: OpenSSH interoperability, exact links and signers, purpose separation, order/gap/repeat/forgery denial passed")
