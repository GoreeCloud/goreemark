"""Synthetic Linux editor save-as, conflict and non-overwrite verification."""
import concurrent.futures,hashlib,json,os,pathlib,subprocess,sys,tempfile
binary=pathlib.Path(sys.argv[1]).resolve()
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(binary),*map(str,args)],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr
    else: assert r.returncode!=0 and not r.stdout
    return r.stdout
with tempfile.TemporaryDirectory(prefix="gmd-editor-") as t:
    root=pathlib.Path(t);src=root/"original.gmd"
    original=b"<!-- goreemark:0.1 -->\n# Original\n"
    candidate=original.replace(b"Original",b"Edited")
    src.write_bytes(original)
    opened=json.loads(run("editor-open",src))
    revision=opened["revision"]
    assert revision==hashlib.sha256(original).hexdigest()
    assert opened["source"].encode()==original
    assert json.loads(run("editor-preview",src,revision,data=candidate))["document"]["blocks"][0]["text"]=="Edited"
    for bad in [b"invalid header",original.replace(b"\n",b"\r\n"),original+b"\xe2\x80\xa8",original+b"x"*262144]:
        run("editor-preview",src,revision,data=bad,ok=False)
    out=root/"copy.gmd"
    reply=json.loads(run("editor-save-as",src,revision,out,data=candidate))
    assert reply["saved"] and reply["previous_revision"]==revision and reply["revision"]==hashlib.sha256(out.read_bytes()).hexdigest()
    assert out.read_bytes()==candidate and src.read_bytes()==original and out.stat().st_mode&0o077==0
    run("editor-save-as",src,revision,out,data=original,ok=False)
    run("editor-save-as",src,revision,src,data=candidate,ok=False)
    link=root/"link.gmd";link.symlink_to(root/"absent")
    run("editor-save-as",src,revision,link,data=candidate,ok=False)
    assert link.is_symlink() and not (root/"absent").exists()
    src.write_bytes(candidate)
    run("editor-save-as",src,revision,root/"stale.gmd",data=original,ok=False)
    assert not (root/"stale.gmd").exists()
    src.write_bytes(original)
    target=root/"race.gmd"
    variants=[candidate,candidate+b"More\n"]
    def attempt(data):
        return subprocess.run([str(binary),"editor-save-as",str(src),revision,str(target)],input=data,capture_output=True,timeout=15)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results=list(pool.map(attempt,variants))
    assert sum(r.returncode==0 for r in results)==1
    winner=next(i for i,r in enumerate(results) if r.returncode==0)
    assert target.read_bytes()==variants[winner]
    assert not list(root.glob(".goreemark-stage-*"))
    assert src.read_bytes()==original and out.read_bytes()==candidate
    crlf=original.replace(b"\n",b"\r\n")
    src.write_bytes(crlf)
    opened=json.loads(run("editor-open",src))
    rev=opened["revision"]
    assert opened["newline"]=="CRLF" and opened["source"].encode()==original
    assert rev==hashlib.sha256(crlf).hexdigest()
    exact=root/"exact-crlf.gmd"
    run("editor-save-as",src,rev,exact,data=original)
    assert exact.read_bytes()==crlf
    edited=root/"edited-crlf.gmd"
    run("editor-save-as",src,rev,edited,data=candidate)
    assert edited.read_bytes()==candidate.replace(b"\n",b"\r\n") and src.read_bytes()==crlf
    for mixed in [crlf+b"LF\n",crlf+b"bare\r"]:
        src.write_bytes(mixed);run("editor-open",src,ok=False)
# A new document exists only in memory until its first save.
with tempfile.TemporaryDirectory(prefix="gmd-editor-new-") as t:
    root=pathlib.Path(t)
    made=json.loads(run("editor-new"))
    start=made["source"].encode()
    assert start==b"<!-- goreemark:0.1 -->\n# Untitled\n" and made["revision"]==hashlib.sha256(start).hexdigest()
    assert made["document_id"] is None and made["newline"]=="LF" and not list(root.iterdir())
    draft=start.replace(b"Untitled",b"Shopping")+b"\nMilk\n"
    assert json.loads(run("editor-new-preview",data=draft))["document"]["blocks"][0]["text"]=="Shopping"
    bad=[b"",b"# No profile\n",draft.replace(b"\n",b"\r\n"),b"\xff",draft+b"\xe2\x80\xa8",draft+b"x"*262144,b"<!-- goreemark:0.1 -->\n<!-- gmd:meta\ntitle: x\n-->\n# X\n"]
    for data in bad:
        run("editor-new-preview",data=data,ok=False)
        run("editor-new-save",root/"bad.gmd",data=data,ok=False)
    assert not list(root.iterdir())
    out=root/"shopping.gmd"
    reply=json.loads(run("editor-new-save",out,data=draft))
    assert reply["saved"] and reply["previous_revision"]==made["revision"] and reply["revision"]==hashlib.sha256(draft).hexdigest()
    assert out.read_bytes()==draft and out.stat().st_mode&0o077==0
    assert json.loads(run("editor-open",out))["revision"]==reply["revision"]
    link=root/"link.gmd";link.symlink_to(root/"absent")
    for dest in [out,link,root/"note.txt",root/"none/x.gmd","relative.gmd"]:
        run("editor-new-save",dest,data=start,ok=False)
    run("editor-new","extra",ok=False);run("editor-new-save",data=draft,ok=False)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results=list(pool.map(lambda d:subprocess.run([str(binary),"editor-new-save",str(root/"race.gmd")],input=d,capture_output=True,timeout=15).returncode,[draft,start]))
    assert sorted(results)[0]==0 and sorted(results)[1]!=0
    assert (root/"race.gmd").read_bytes()==[draft,start][results.index(0)]
    assert out.read_bytes()==draft and sorted(f.name for f in root.iterdir())==["link.gmd","race.gmd","shopping.gmd"]
print("Editor: new document in memory, first save without overwrite, refused drafts and destinations passed")
print("Editor: exact source, validation, private copy, stale revision, no-overwrite, concurrent exclusive creation and cleanup passed")
