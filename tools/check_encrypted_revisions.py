"""Independent age interoperability and revision/recovery type separation."""
import hashlib,json,pathlib,subprocess,sys,tempfile
b,age,keygen=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:])
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(a) for a in args],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr
    else: assert r.returncode!=0 and not r.stdout
    return r.stdout
with tempfile.TemporaryDirectory(prefix="gmd-encrypted-revisions-") as tmp:
    p=pathlib.Path(tmp)
    ids=[p/"one",p/"two",p/"wrong"]
    for k in ids:run(keygen,"-o",k);k.chmod(0o600)
    recipients=[run(keygen,"-y",k).decode().strip() for k in ids]
    original=b"<!-- goreemark:0.1 -->\r\n# Original\r\n"
    src=p/"source.gmd";src.write_bytes(original)
    rev=hashlib.sha256(original).hexdigest()
    draft=original.replace(b"\r\n",b"\n").replace(b"Original",b"Updated")
    updated=draft.replace(b"\n",b"\r\n")
    left=p/"left.gmdrev.age";right=p/"right.gmdrev.age"
    snapshot=lambda path,data,*keys:json.loads(run(b,"editor-revision-snapshot-encrypted",src,rev,path,*keys,data=data))
    a=snapshot(left,original.replace(b"\r\n",b"\n"),recipients[0])
    c=snapshot(right,draft,*recipients[:2])
    assert c["encrypted"] and c["revision"]==hashlib.sha256(updated).hexdigest()
    assert a["revision"]==rev
    assert set(p.iterdir())==set(ids+[src,left,right])
    cipher=right.read_bytes()
    assert cipher.startswith(b"age-encryption.org/v1\n") and updated not in cipher
    assert right.stat().st_mode&0o077==0
    for k in ids[:2]:
        info=json.loads(run(b,"editor-revision-inspect-encrypted",right,k))
        assert info["encrypted"] and info["newline"]=="CRLF" and info["revision"]==c["revision"] and "source" not in info
    d=json.loads(run(b,"editor-revision-diff-encrypted",left,ids[0],right,ids[1]))
    assert d["encrypted"] and [r["text"] for r in d["rows"]]==["# Original","# Updated"]
    assert [r["ending"] for r in d["rows"]]==["CRLF","CRLF"]
    plain=run(age,"-d","-i",ids[0],data=cipher)
    assert json.loads(plain)["source"].encode()==updated
    external=p/"external.gmdrev.age"
    external.write_bytes(run(age,"-r",recipients[1],data=plain))
    assert json.loads(run(b,"editor-revision-inspect-encrypted",external,ids[1]))["revision"]==c["revision"]
    dest=p/"restored.gmd"
    run(b,"editor-revision-restore-plaintext",right,ids[0],c["revision"],dest)
    assert dest.read_bytes()==updated and dest.stat().st_mode&0o077==0
    run(b,"editor-revision-restore-plaintext",right,ids[0],rev,p/"denied.gmd",ok=False)
    run(b,"editor-revision-restore-plaintext",right,ids[0],c["revision"],src,ok=False)
    run(b,"editor-revision-restore-plaintext",right,ids[0],c["revision"],dest,ok=False)
    run(b,"editor-revision-inspect-encrypted",right,ids[2],ok=False)
    run(b,"editor-revision-diff-encrypted",left,ids[0],right,ids[2],ok=False)
    run(b,"editor-recover-encrypted",right,ids[0],ok=False)
    run(b,"package-decrypt",right,ids[0],ok=False)
    run(b,"editor-revision-inspect",right,ok=False)
    recovery=p/"draft.gmdrecover.age"
    run(b,"editor-checkpoint-encrypted",rev,recovery,recipients[0],data=draft)
    wrongtype=p/"wrongtype.gmdrev.age";wrongtype.write_bytes(recovery.read_bytes())
    run(b,"editor-revision-inspect-encrypted",wrongtype,ids[0],ok=False)
    for i,raw in enumerate([cipher[:-1],cipher+b"x",cipher[:-1]+bytes([cipher[-1]^1])]):
        f=p/f"bad{i}.gmdrev.age";f.write_bytes(raw)
        run(b,"editor-revision-inspect-encrypted",f,ids[0],ok=False)
    external.write_bytes(run(age,"-r",recipients[0],data=plain+b" "))
    run(b,"editor-revision-inspect-encrypted",external,ids[0],ok=False)
    ids[0].chmod(0o644);run(b,"editor-revision-inspect-encrypted",right,ids[0],ok=False);ids[0].chmod(0o600)
    for name,source,expected,keys in [("invalid",b"bad",rev,[recipients[0]]),("stale",draft,"0"*64,[recipients[0]]),("duplicate",draft,rev,[recipients[0]]*2)]:
        f=p/f"{name}.gmdrev.age"
        run(b,"editor-revision-snapshot-encrypted",src,expected,f,*keys,data=source,ok=False)
        assert not f.exists()
    run(b,"editor-revision-snapshot-encrypted",src,rev,right,recipients[0],data=draft,ok=False)
    assert src.read_bytes()==original and right.read_bytes()==cipher and not list(p.glob(".goreemark-stage-*"))
print("Encrypted revisions: standard age interop, explicit identities, exact CRLF restore, bounded diff, tamper/type/conflict/collision denial passed")
