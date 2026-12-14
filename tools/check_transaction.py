"""Guarded private local replacement, exact backup, cooperative lock and denial."""
import concurrent.futures, fcntl, hashlib, json, os, pathlib, subprocess, sys, tempfile
b=pathlib.Path(sys.argv[1]).resolve()
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(b),*map(str,args)],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr;return json.loads(r.stdout)
    assert r.returncode!=0 and not r.stdout
def digest(x):return hashlib.sha256(x).hexdigest()
with tempfile.TemporaryDirectory(prefix="gmd-transaction-") as tmp:
    p=pathlib.Path(tmp).resolve();p.chmod(0o700)
    lf=b"<!-- goreemark:0.1 -->\n# Original\n"
    before=lf.replace(b"\n",b"\r\n")
    draft=lf.replace(b"Original",b"Updated");after=draft.replace(b"\n",b"\r\n")
    src=p/"source.gmd";src.write_bytes(before);src.chmod(0o600)
    rev=digest(before);backup=p/"backup.gmd"
    def replace(dest=backup,data=draft,expected=rev,source=src,ok=True):
        return run("editor-replace-local",source,expected,dest,data=data,ok=ok)
    fd=os.open(p,os.O_RDONLY)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
        replace(ok=False)
        assert not backup.exists() and src.read_bytes()==before
    finally:os.close(fd)
    replace(data=b"bad",ok=False)
    replace(data=lf,ok=False)
    replace(expected="0"*64,ok=False)
    replace(dest=src,ok=False)
    src.chmod(0o644);replace(ok=False);src.chmod(0o600)
    p.chmod(0o755);replace(ok=False);p.chmod(0o700)
    link=p/"link.gmd";link.symlink_to(src);replace(source=link,ok=False)
    hard=p/"hard.gmd";os.link(src,hard);replace(ok=False);hard.unlink()
    sub=p/"sub";sub.mkdir(mode=0o700);replace(dest=sub/"backup.gmd",ok=False)
    backup.write_bytes(b"existing");replace(ok=False);assert backup.read_bytes()==b"existing";backup.unlink()
    assert src.read_bytes()==before
    result=replace()
    assert result["saved"] and result["backup_verified"] and result["previous_revision"]==rev and result["revision"]==digest(after)
    assert src.read_bytes()==after and backup.read_bytes()==before
    assert src.stat().st_mode&0o777==backup.stat().st_mode&0o777==0o600
    replace(dest=p/"stale.gmd",ok=False)
    # Restore by explicitly guarded replacement with a second backup.
    r=replace(dest=p/"updated-backup.gmd",data=lf,expected=digest(after))
    assert r["revision"]==rev and src.read_bytes()==before and (p/"updated-backup.gmd").read_bytes()==after
    def race(i):
        return subprocess.run([str(b),"editor-replace-local",str(src),rev,str(p/f"race{i}.gmd")],input=draft+str(i).encode(),capture_output=True,timeout=15)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:results=list(pool.map(race,[0,1]))
    assert sum(r.returncode==0 for r in results)==1
    winner=next(i for i,r in enumerate(results) if r.returncode==0)
    assert (p/f"race{winner}.gmd").read_bytes()==before
    assert not (p/f"race{1-winner}.gmd").exists()
    assert src.read_bytes()==(draft+str(winner).encode()).replace(b"\n",b"\r\n")
    assert not list(p.glob(".goreemark-stage-*"))
print("Local replacement: independent directory lock, exact CRLF backup and restore, stale/conflict/mode/link/collision denial, cooperating race passed")
