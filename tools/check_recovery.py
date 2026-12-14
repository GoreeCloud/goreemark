"""Synthetic recovery checkpoint integrity, exclusive creation and exact restoration."""
import concurrent.futures, hashlib, json, pathlib, subprocess, sys, tempfile
binary=pathlib.Path(sys.argv[1]).resolve()
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(binary),*map(str,args)],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr
    else: assert r.returncode!=0 and not r.stdout
    return r.stdout
with tempfile.TemporaryDirectory(prefix="gmd-recovery-") as t:
    root=pathlib.Path(t)
    original=b"<!-- goreemark:0.1 -->\n# Original\n"
    revision=hashlib.sha256(original).hexdigest()
    # A broken draft is intentionally recoverable but not a valid document.
    draft="invalid header\n**draft café**\n".encode()
    src=root/"original.gmd";src.write_bytes(original)
    record=root/"draft.gmdrecover"
    assert json.loads(run("editor-checkpoint",revision,record,data=draft))["saved"]
    assert record.stat().st_mode&0o077==0
    raw=record.read_bytes()
    result=json.loads(run("editor-recover",record))
    assert result["revision"]==revision and result["source"].encode()==draft
    run("editor-preview",src,revision,data=draft,ok=False)
    run("editor-checkpoint",revision,record,data=original,ok=False)
    assert record.read_bytes()==raw
    for i,bad in enumerate([raw[:-1],raw+b" ",raw.replace(b"invalid header",b"changed header"),raw.replace(b'"version":1',b'"version":2'),raw.replace(b'"version":1',b'"extra":0,"version":1'),raw.replace(b'"version":1',b'"version":1,"version":1')]):
        p=root/f"bad{i}.gmdrecover";p.write_bytes(bad)
        run("editor-recover",p,ok=False)
    for i,(rev,content) in enumerate([("bad",draft),(revision,b"\xff"),(revision,b"x\r\n"),(revision,b"\0"),(revision,b"x"*262145)]):
        p=root/f"invalid{i}.gmdrecover";run("editor-checkpoint",rev,p,data=content,ok=False);assert not p.exists()
    link=root/"linked.gmdrecover";link.symlink_to(record)
    run("editor-recover",link,ok=False)
    run("editor-checkpoint",revision,link,data=draft,ok=False)
    assert link.is_symlink() and record.read_bytes()==raw
    target=root/"race.gmdrecover"
    def attempt(data):
        return subprocess.run([str(binary),"editor-checkpoint",revision,str(target)],input=data,capture_output=True,timeout=15)
    variants=[draft,draft+b"second"]
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results=list(pool.map(attempt,variants))
    assert sum(r.returncode==0 for r in results)==1
    winner=next(i for i,r in enumerate(results) if r.returncode==0)
    assert json.loads(run("editor-recover",target))["source"].encode()==variants[winner]
    assert not list(root.glob(".goreemark-stage-*"))
    assert src.read_bytes()==original
print("Recovery: exact invalid-draft restore, corruption/framing denial, private exclusive copy, collision and original preservation passed")
