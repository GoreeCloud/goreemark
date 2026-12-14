"""Read-only interrupted-save classification using synthetic byte digests."""
import fcntl, hashlib, json, os, pathlib, subprocess, sys, tempfile
b=pathlib.Path(sys.argv[1]).resolve()
before=b"<!-- goreemark:0.1 -->\r\n# Original\r\n"
after=before.replace(b"Original",b"Updated")
digest=lambda v:hashlib.sha256(v).hexdigest()
with tempfile.TemporaryDirectory(prefix="gmd-inspect-") as tmp:
    p=pathlib.Path(tmp).resolve();p.chmod(0o700)
    src=p/"source.gmd";bak=p/"backup.gmd";stage=p/".goreemark-stage-123-0"
    def put(path,data):
        path.write_bytes(data);path.chmod(0o600)
    def state():
        return {x.name:(x.lstat().st_mode,x.lstat().st_mtime_ns,x.read_bytes()) for x in p.iterdir() if x.is_file() and not x.is_symlink()}
    def run(*,source=src,backup=bak,residue=stage,old=digest(before),new=digest(after),ok=True):
        prior=state()
        args=[str(b),"editor-inspect-interrupted-save",str(source),old,new,str(backup)]
        if residue is not None:args.append(str(residue))
        r=subprocess.run(args,capture_output=True,timeout=10)
        assert state()==prior
        if not ok:
            assert r.returncode!=0 and not r.stdout
            return
        assert r.returncode==0,r.stderr
        result=json.loads(r.stdout)
        assert not result["durability_verified"] and not result["provenance_verified"]
        assert b"Original" not in r.stdout and b"Updated" not in r.stdout
        return result
    put(src,before);put(stage,after)
    r=run();assert r["pattern"]=="original-with-selected-candidate" and r["backup"]["state"]=="missing"
    put(bak,before)
    r=run();assert r["pattern"]=="original-and-backup-with-selected-candidate"
    put(src,after);stage.unlink()
    r=run();assert r["pattern"]=="candidate-and-original-backup" and r["stage"]["state"]=="missing"
    assert run(residue=None)["stage"]["state"]=="not-selected"
    assert r["source"]["revision"]==digest(after) and r["backup"]["bytes"]==len(before)
    put(src,b"unrelated")
    assert run()["pattern"]=="unresolved" and run()["source"]["state"]=="other"
    src.unlink();assert run()["source"]["state"]=="missing"
    put(src,before);put(stage,b"partial")
    assert run()["pattern"]=="unresolved"
    run(old="invalid",ok=False);run(new=digest(before),ok=False)
    run(backup=src,ok=False);run(residue=p/"arbitrary",ok=False)
    run(backup=p/"sub"/"backup.gmd",ok=False)
    src.chmod(0o644);run(ok=False);src.chmod(0o600)
    p.chmod(0o755);run(ok=False);p.chmod(0o700)
    stage.unlink();stage.symlink_to(src);run(ok=False);stage.unlink()
    os.link(src,stage);run(ok=False);stage.unlink()
    put(stage,b"x"*262145);run(ok=False);stage.unlink()
    fd=os.open(p,os.O_RDONLY)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
        run(ok=False)
    finally:os.close(fd)
    # A different file with identical bytes is only a match, not provenance.
    put(src,after);put(bak,before)
    r=run(residue=None);assert r["pattern"]=="candidate-and-original-backup"
print("Interrupted save inspection: three observed patterns, unresolved/missing/other states, read-only byte preservation and private-path/lock/bound denials passed")
