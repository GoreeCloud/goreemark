"""Synthetic receipt verification; no recovery action or source content in receipt."""
import hashlib,json,pathlib,subprocess,sys,tempfile,fcntl,os
b=pathlib.Path(sys.argv[1]).resolve()
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(b),*map(str,args)],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr;return json.loads(r.stdout)
    assert r.returncode!=0 and not r.stdout
with tempfile.TemporaryDirectory(prefix="gmd-receipt-") as tmp:
    p=pathlib.Path(tmp).resolve();p.chmod(0o700)
    src=p/"source.gmd";backup=p/"backup.gmd";receipt=p/"intent.gmdtxn"
    old=b"<!-- goreemark:0.1 -->\r\n# Original\r\n"
    draft=b"<!-- goreemark:0.1 -->\n# Updated\n"
    new=draft.replace(b"\n",b"\r\n")
    digest=lambda x:hashlib.sha256(x).hexdigest()
    src.write_bytes(old);src.chmod(0o600)
    def replace(backup=backup,receipt=receipt,expected=digest(old),data=draft,ok=True):
        return run("editor-replace-local-with-receipt",src,expected,backup,receipt,data=data,ok=ok)
    replace(expected="0"*64,ok=False)
    replace(data=b"bad",ok=False)
    assert not receipt.exists() and not backup.exists() and src.read_bytes()==old
    backup.write_bytes(b"existing");replace(ok=False);assert not receipt.exists();backup.unlink()
    receipt.write_bytes(b"existing");replace(ok=False);assert receipt.read_bytes()==b"existing" and not backup.exists();receipt.unlink()
    result=replace()
    assert result["receipt_published"] and result["revision"]==digest(new)
    assert src.read_bytes()==new and backup.read_bytes()==old
    raw=receipt.read_bytes()
    assert receipt.stat().st_mode&0o777==0o600 and b"Updated" not in raw
    info=run("editor-read-save-receipt",receipt)
    r=info["intent"]
    assert r["before"]==digest(old) and r["after"]==digest(new)
    assert r["source"]==src.name and r["backup"]==backup.name
    assert not any(info[k] for k in ("completion_verified","durability_verified","provenance_verified"))
    state=run("editor-inspect-interrupted-save",src,r["before"],r["after"],backup,p/r["stage"])
    assert state["pattern"]=="candidate-and-original-backup"
    replace(backup=p/"new-backup.gmd",expected=digest(new),data=old.replace(b"\r\n",b"\n"),ok=False)
    assert receipt.read_bytes()==raw and src.read_bytes()==new
    for i,bad in enumerate([raw+b" ",raw[:-1],raw.replace(b"source.gmd",b"../bad.gmd"),raw.replace(digest(old).encode(),b"0"*64)]):
        f=p/f"bad{i}.gmdtxn";f.write_bytes(bad);f.chmod(0o600)
        run("editor-read-save-receipt",f,ok=False)
    receipt.chmod(0o644);run("editor-read-save-receipt",receipt,ok=False);receipt.chmod(0o600)
    link=p/"link.gmdtxn";link.symlink_to(receipt);run("editor-read-save-receipt",link,ok=False);link.unlink()
    fd=os.open(p,os.O_RDONLY)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
        run("editor-read-save-receipt",receipt,ok=False)
    finally:os.close(fd)
    assert not list(p.glob(".goreemark-stage-*"))
print("Save intent receipt: exact CRLF revisions, immutable private receipt, independent inspection, corruption/collision/lock denials passed")
