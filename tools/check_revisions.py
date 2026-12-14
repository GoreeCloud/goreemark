"""Independent synthetic tests of explicit validated source history."""
import concurrent.futures, hashlib, json, pathlib, subprocess, sys, tempfile
binary=pathlib.Path(sys.argv[1]).resolve()
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(binary),*map(str,args)],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr
    else: assert r.returncode!=0 and not r.stdout
    return json.loads(r.stdout) if ok else None
def digest(data):return hashlib.sha256(data).hexdigest()
with tempfile.TemporaryDirectory(prefix="gmd-revisions-") as t:
    p=pathlib.Path(t);src=p/"original.gmd"
    lf=b"<!-- goreemark:0.1 -->\n# Test\n\nOriginal\n\nEnd\n"
    original=lf.replace(b"\n",b"\r\n")
    src.write_bytes(original);parent=digest(original)
    left=p/"left.gmdrev";right=p/"right.gmdrev"
    candidate=lf.replace(b"Original",b"Updated").replace(b"End",b"More\nEnd")
    updated=candidate.replace(b"\n",b"\r\n")
    a=run("editor-revision-snapshot",src,parent,left,data=lf)
    b=run("editor-revision-snapshot",src,parent,right,data=candidate)
    assert a["revision"]==parent and b["revision"]==digest(updated)
    assert a["parent"]==b["parent"]==parent
    assert left.stat().st_mode&0o077==right.stat().st_mode&0o077==0
    info=run("editor-revision-inspect",right)
    assert info["bytes"]==len(updated) and info["newline"]=="CRLF" and info["revision"]==digest(updated)
    assert "source" not in info
    comparison=run("editor-revision-compare",left,right)
    assert comparison["same_recorded_parent"] and not comparison["identical"]
    assert comparison["common_prefix_lines"]==3 and comparison["common_suffix_lines"]==1
    assert comparison["left_changed_lines"]==2 and comparison["right_changed_lines"]==3
    assert run("editor-revision-compare",left,left)["identical"]
    assert run("editor-revision-compare",right,left)["left_changed_lines"]==3
    dest=p/"restored.gmd";run("editor-revision-restore",right,b["revision"],dest)
    assert dest.read_bytes()==updated and src.read_bytes()==original
    run("editor-revision-restore",right,parent,p/"wrong.gmd",ok=False)
    run("editor-revision-restore",right,b["revision"],src,ok=False)
    run("editor-revision-restore",right,b["revision"],dest,ok=False)
    run("editor-revision-snapshot",src,parent,left,data=candidate,ok=False)
    run("editor-revision-snapshot",src,parent,p/"invalid.gmdrev",data=b"bad",ok=False)
    run("editor-revision-snapshot",src,parent,p/"big.gmdrev",data=b"x"*262145,ok=False)
    run("editor-revision-snapshot",src,"0"*64,p/"stale.gmdrev",data=lf,ok=False)
    raw=right.read_bytes()
    for i,bad in enumerate([raw[:-1],raw+b" ",raw.replace(b"Updated",b"Altered"),raw.replace(parent.encode(),b"0"*64,1),raw.replace(b'"version":1',b'"version":2'),raw.replace(b'"version":1',b'"version":1,"version":1')]):
        badpath=p/f"bad{i}.gmdrev";badpath.write_bytes(bad)
        run("editor-revision-inspect",badpath,ok=False)
        run("editor-revision-restore",badpath,b["revision"],p/"bad.gmd",ok=False)
    link=p/"link.gmdrev";link.symlink_to(right)
    run("editor-revision-inspect",link,ok=False)
    run("editor-revision-snapshot",src,parent,link,data=lf,ok=False)
    race=p/"race.gmdrev"
    def attempt(data):
        return subprocess.run([str(binary),"editor-revision-snapshot",str(src),parent,str(race)],input=data,capture_output=True,timeout=15)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results=list(pool.map(attempt,[lf,candidate]))
    assert sum(r.returncode==0 for r in results)==1
    assert not list(p.glob(".goreemark-stage-*"))
    assert right.read_bytes()==raw and src.read_bytes()==original and dest.read_bytes()==updated
print("Revision history: valid snapshots, exact CRLF restoration, bounded line comparison, corruption/conflict/collision denial passed")
