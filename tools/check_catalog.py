"""Explicit private immutable revision catalog verification."""
import hashlib,json,pathlib,subprocess,sys,tempfile,os,fcntl,concurrent.futures
b=pathlib.Path(sys.argv[1]).resolve()
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(b),*map(str,args)],input=data,capture_output=True,timeout=30)
    if ok: assert r.returncode==0,r.stderr;return json.loads(r.stdout)
    assert r.returncode!=0 and not r.stdout
def sha(data):return hashlib.sha256(data).hexdigest()
def put(p,data):p.write_bytes(data);p.chmod(0o600)
def enc(v):return json.dumps(v,sort_keys=True,separators=(",",":"),ensure_ascii=False).encode()
with tempfile.TemporaryDirectory(prefix="gmd-catalog-") as tmp:
    p=pathlib.Path(tmp).resolve();p.chmod(0o700)
    src=p/"source.gmd";base=b"<!-- goreemark:0.1 -->\r\n# Original\r\n";put(src,base)
    a=p/"a.gmdrev";z=p/"z.gmdrev"
    for path,label in [(a,b"One"),(z,b"Two")]:
        run("editor-revision-snapshot",src,sha(base),path,data=base.replace(b"\r\n",b"\n").replace(b"Original",label))
    cat=p/"history.gmdcat";other=p/"other.gmdcat"
    reply=run("editor-catalog-create",cat,z,a);catalog=reply["catalog"];digest=catalog["catalog_sha256"]
    assert reply["saved"] and not reply["ancestry_verified"]
    assert [e["name"] for e in catalog["entries"]]==["a.gmdrev","z.gmdrev"]
    assert all(e["newline"]=="CRLF" and e["parent"]==sha(base) for e in catalog["entries"])
    assert [e["file_sha256"] for e in catalog["entries"]]==[sha(x.read_bytes()) for x in [a,z]]
    raw=cat.read_bytes();assert cat.stat().st_mode&0o777==0o600
    assert b"# One" not in raw and b"# Two" not in raw and str(p).encode() not in raw
    run("editor-catalog-create",other,a,z);assert raw==other.read_bytes()
    info=run("editor-catalog-inspect",cat);assert info["catalog"]==catalog and not info["records_verified"]
    result=run("editor-catalog-verify",cat,digest);assert result["count"]==2 and result["records_verified"] and not result["ancestry_verified"]
    run("editor-catalog-verify",cat,"0"*64,ok=False)
    def states(expect,digest=digest):
        r=run("editor-catalog-states",cat,digest)
        assert [(s["name"],s["state"]) for s in r["states"]]==expect and r["records_verified"]==all(s=="same" for _,s in expect)
        assert r["catalog_sha256"]==digest and not r["ancestry_verified"] and not r["encrypted"]
    states([("a.gmdrev","same"),("z.gmdrev","same")])
    run("editor-catalog-states",cat,"0"*64,ok=False)
    run("editor-catalog-create",cat,a,ok=False);assert cat.read_bytes()==raw
    denied=p/"denied.gmdcat"
    run("editor-catalog-create",denied,a,a,ok=False)
    run("editor-catalog-create",denied,*([a]*33),ok=False)
    encrypted=p/"secret.gmdrev.age";put(encrypted,b"synthetic")
    run("editor-catalog-create",denied,encrypted,ok=False)
    sub=p/"sub";sub.mkdir(mode=0o700);foreign=sub/"outside.gmdrev";put(foreign,a.read_bytes())
    run("editor-catalog-create",denied,foreign,ok=False)
    saved=z.read_bytes();z.unlink()
    assert run("editor-catalog-inspect",cat)["catalog"]==catalog
    run("editor-catalog-verify",cat,digest,ok=False);states([("a.gmdrev","same"),("z.gmdrev","missing")])
    put(z,a.read_bytes());run("editor-catalog-verify",cat,digest,ok=False);states([("a.gmdrev","same"),("z.gmdrev","changed")])
    put(z,b"damaged");states([("a.gmdrev","same"),("z.gmdrev","unreadable")]);z.unlink()
    z.symlink_to(a);states([("a.gmdrev","same"),("z.gmdrev","unreadable")]);z.unlink();put(z,saved)
    z.chmod(0o644);run("editor-catalog-verify",cat,digest,ok=False);states([("a.gmdrev","same"),("z.gmdrev","unreadable")]);z.chmod(0o600)
    states([("a.gmdrev","same"),("z.gmdrev","same")])
    link=p/"link.gmdrev";link.symlink_to(a);run("editor-catalog-create",denied,link,ok=False);link.unlink()
    os.link(a,link);run("editor-catalog-create",denied,a,ok=False);link.unlink()
    cat.chmod(0o644);run("editor-catalog-inspect",cat,ok=False);cat.chmod(0o600)
    bad=p/"bad.gmdcat";put(bad,raw+b" ");run("editor-catalog-inspect",bad,ok=False)
    forged=json.loads(raw);forged.pop("catalog_sha256");forged["entries"][0]["name"]="../a.gmdrev";forged["catalog_sha256"]=sha(enc(forged))
    put(bad,enc(forged));run("editor-catalog-inspect",bad,ok=False)
    fd=os.open(p,os.O_RDONLY)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB);run("editor-catalog-inspect",cat,ok=False)
    finally:os.close(fd)
    p.chmod(0o755);run("editor-catalog-inspect",cat,ok=False);p.chmod(0o700)
    # Actual distinct upper-bound entries, not just duplicate arguments.
    many=[]
    for i in range(32):
        f=p/f"record-{i:02}.gmdrev";put(f,a.read_bytes());many.append(f)
    full=p/"full.gmdcat"
    result=run("editor-catalog-create",full,*reversed(many))
    assert len(result["catalog"]["entries"])==32
    assert run("editor-catalog-verify",full,result["catalog"]["catalog_sha256"])["count"]==32
    run("editor-catalog-create",denied,*many,a,ok=False)
    invalid=p/"invalid.gmdrev";put(invalid,b"not a revision")
    run("editor-catalog-create",denied,invalid,ok=False)
    assert not denied.exists()
    race=p/"race.gmdcat"
    def attempt(_):return subprocess.run([str(b),"editor-catalog-create",str(race),str(a),str(z)],capture_output=True,timeout=30)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:rs=list(pool.map(attempt,range(2)))
    assert sum(r.returncode==0 for r in rs)==1 and race.read_bytes()==raw
    assert src.read_bytes()==base and cat.read_bytes()==raw and not list(p.glob(".goreemark-stage-*"))
print("Revision catalog: deterministic private manifest, exact record verification, missing/changed and unsafe input denial, collision and concurrent publication passed")
