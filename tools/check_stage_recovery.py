"""Explicit recovery of receipt-bound stage bytes, using disposable local files."""
import concurrent.futures, fcntl, hashlib, json, os, pathlib, subprocess, sys, tempfile
b=pathlib.Path(sys.argv[1]).resolve()
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(b),*map(str,args)],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr;return json.loads(r.stdout)
    assert r.returncode!=0 and not r.stdout
def sha(data):return hashlib.sha256(data).hexdigest()
def put(p,data):
    p.write_bytes(data);p.chmod(0o600)
with tempfile.TemporaryDirectory(prefix="gmd-stage-copy-") as tmp:
    p=pathlib.Path(tmp).resolve();p.chmod(0o700)
    old=b"<!-- goreemark:0.1 -->\r\n# Original\r\n"
    draft=b"<!-- goreemark:0.1 -->\n# Updated\n"
    new=draft.replace(b"\n",b"\r\n")
    src=p/"source.gmd";backup=p/"backup.gmd";receipt=p/"intent.gmdtxn"
    put(src,old)
    run("editor-replace-local-with-receipt",src,sha(old),backup,receipt,data=draft)
    intent=run("editor-read-save-receipt",receipt)["intent"]
    stage=p/intent["stage"];put(stage,new) # synthetic pre-rename residue
    raw=receipt.read_bytes();record=intent["record_sha256"]
    dest=p/"recovered.gmd"
    def recover(destination=dest,basis=backup,selected=stage,digest=record,record_path=receipt,ok=True):
        return run("editor-recover-stage-copy",record_path,digest,basis,selected,destination,ok=ok)
    result=recover()
    assert result["recovered"] and result["revision"]==sha(new)
    assert not result["provenance_verified"] and not result["transaction_completion_verified"]
    assert dest.read_bytes()==new and dest.stat().st_mode&0o777==0o600
    recover(ok=False);recover(destination=src,ok=False);recover(destination=backup,ok=False)
    recover(destination=p/"invalid.gmd",basis=src,ok=False)
    recover(destination=p/"invalid.gmd",digest="0"*64,ok=False)
    other=p/"unrelated.gmd";put(other,old)
    recover(destination=p/"invalid.gmd",basis=other,ok=False)
    other_stage=p/".goreemark-stage-999-999";put(other_stage,new)
    recover(destination=p/"invalid.gmd",selected=other_stage,ok=False)
    put(stage,b"wrong");recover(destination=p/"invalid.gmd",ok=False);put(stage,new)
    stage.chmod(0o644);recover(destination=p/"invalid.gmd",ok=False);stage.chmod(0o600)
    stage.unlink();stage.symlink_to(dest);recover(destination=p/"invalid.gmd",ok=False);stage.unlink()
    os.link(dest,stage);recover(destination=p/"invalid.gmd",ok=False);stage.unlink()
    put(stage,new)
    bad=p/"bad.gmdtxn";put(bad,raw+b" ")
    recover(destination=p/"invalid.gmd",record_path=bad,ok=False)
    # Even self-consistent but unauthenticated receipt metadata is not sufficient:
    # verify candidate format and exact original header/newline convention.
    forged=dict(intent)
    forged["after"]=sha(b"invalid source")
    forged.pop("record_sha256")
    encode=lambda obj:json.dumps(obj,sort_keys=True,separators=(",",":"),ensure_ascii=False).encode()
    forged["record_sha256"]=sha(encode(forged))
    put(bad,encode(forged));put(stage,b"invalid source")
    recover(destination=p/"invalid.gmd",record_path=bad,digest=forged["record_sha256"],ok=False)
    put(stage,new)
    fd=os.open(p,os.O_RDONLY)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
        recover(destination=p/"invalid.gmd",ok=False)
    finally:os.close(fd)
    assert not (p/"invalid.gmd").exists()
    # A missing recorded source may not be silently recreated as the destination.
    src.unlink();recover(destination=src,ok=False);put(src,new)
    race=p/"race.gmd"
    def attempt(_):
        return subprocess.run([str(b),"editor-recover-stage-copy",str(receipt),record,str(backup),str(stage),str(race)],capture_output=True,timeout=15)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:rs=list(pool.map(attempt,range(2)))
    assert sum(r.returncode==0 for r in rs)==1 and race.read_bytes()==new
    assert src.read_bytes()==new and backup.read_bytes()==old and stage.read_bytes()==new and receipt.read_bytes()==raw
    assert set(p.glob(".goreemark-stage-*"))=={stage,other_stage}
print("Receipt-bound stage recovery: exact CRLF copy, preserved inputs, guarded format/digest/path/permission/lock/collision denials and cooperating race passed")
