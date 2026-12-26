"""Independent age interoperability and explicit confidential catalog admission."""
import hashlib,json,pathlib,subprocess,sys,tempfile,os,fcntl
b,age,keygen=map(lambda p:pathlib.Path(p).resolve(),sys.argv[1:4])
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(b),*map(str,args)],input=data,capture_output=True,timeout=30)
    if ok:
        assert r.returncode==0,r.stderr
        return json.loads(r.stdout)
    assert r.returncode!=0 and not r.stdout
def sha(data):return hashlib.sha256(data).hexdigest()
def put(p,data):p.write_bytes(data);p.chmod(0o600)
def enc(v):return json.dumps(v,sort_keys=True,separators=(",",":"),ensure_ascii=False).encode()
with tempfile.TemporaryDirectory(prefix="gmd-encrypted-catalog-") as tmp:
    p=pathlib.Path(tmp).resolve();p.chmod(0o700)
    identities=[p/n for n in ("record-key","catalog-key","wrong-key")]
    for f in identities:
        subprocess.run([str(keygen),"-o",str(f)],check=True,capture_output=True);f.chmod(0o600)
    rid,cid,wrong=identities
    recipient,cat_recipient=[subprocess.check_output([str(keygen),"-y",str(f)]).decode().strip() for f in [rid,cid]]
    src=p/"source.gmd";base=b"<!-- goreemark:0.1 -->\r\n# Original\r\n";put(src,base)
    a=p/"a.gmdrev.age";z=p/"z.gmdrev.age"
    for path,label in [(a,b"Secret One"),(z,b"Secret Two")]:
        run("editor-revision-snapshot-encrypted",src,sha(base),path,recipient,data=base.replace(b"\r\n",b"\n").replace(b"Original",label))
    cat=p/"history.gmdcat.age";denied=p/"denied.gmdcat.age"
    reply=run("editor-catalog-create-encrypted",cat,rid,cat_recipient,z,a)
    assert reply=={"version":1,"saved":True,"encrypted":True,"ancestry_verified":False}
    raw=cat.read_bytes();assert cat.stat().st_mode&0o777==0o600
    assert b"Secret" not in raw and b"a.gmdrev.age" not in raw
    plaintext=subprocess.check_output([str(age),"-d","-i",str(cid),str(cat)])
    catalog=json.loads(plaintext);digest=catalog["catalog_sha256"]
    assert catalog["kind"]=="goreemark-encrypted-revision-catalog"
    assert [e["name"] for e in catalog["entries"]]==["a.gmdrev.age","z.gmdrev.age"]
    assert [e["file_sha256"] for e in catalog["entries"]]==[sha(x.read_bytes()) for x in [a,z]]
    assert all(e["newline"]=="CRLF" and e["parent"]==sha(base) for e in catalog["entries"])
    assert b"Secret One" not in plaintext and str(p).encode() not in plaintext
    unsigned=dict(catalog);unsigned.pop("catalog_sha256");assert sha(enc(unsigned))==digest and enc(catalog)==plaintext
    def inspect(path=cat,identity=cid,ok=True):return run("editor-catalog-inspect-encrypted",path,identity,ok=ok)
    def verify(expected=digest,catalog_key=cid,record_key=rid,path=cat,ok=True):
        return run("editor-catalog-verify-encrypted",path,expected,catalog_key,record_key,ok=ok)
    assert inspect()["catalog"]==catalog and not inspect()["records_verified"]
    assert verify()["records_verified"] and not verify()["ancestry_verified"]
    def states(expect,record_key=rid):
        r=run("editor-catalog-states-encrypted",cat,digest,cid,record_key)
        assert [s["state"] for s in r["states"]]==expect and [s["name"] for s in r["states"]]==["a.gmdrev.age","z.gmdrev.age"],r
        assert r["records_verified"]==all(s=="same" for s in expect) and r["encrypted"] and not r["ancestry_verified"]
    states(["same","same"]);states(["unreadable","unreadable"],record_key=cid)
    run("editor-catalog-states-encrypted",cat,digest,wrong,rid,ok=False)
    run("editor-catalog-states-encrypted",cat,"0"*64,cid,rid,ok=False)
    inspect(identity=rid,ok=False);verify(catalog_key=wrong,ok=False);verify(record_key=cid,ok=False)
    verify(expected="0"*64,ok=False)
    wrong.chmod(0o644);inspect(identity=wrong,ok=False);wrong.chmod(0o600)
    def create(*records,output=denied,identity=rid,key=cat_recipient,ok=False):
        return run("editor-catalog-create-encrypted",output,identity,key,*records,ok=ok)
    create(a,z,output=cat);assert cat.read_bytes()==raw
    create(a,a);create(a,identity=wrong);create(a,key="invalid")
    create(*([a]*33))
    plain=p/"plaintext.gmdrev";run("editor-revision-snapshot",src,sha(base),plain,data=base.replace(b"\r\n",b"\n"))
    create(plain);create(a,output=p/"unsafe.gmdcat")
    saved=z.read_bytes();z.unlink()
    assert inspect()["catalog"]==catalog;verify(ok=False);states(["same","missing"])
    put(z,a.read_bytes());verify(ok=False);states(["same","changed"]);put(z,saved)
    z.chmod(0o644);verify(ok=False);states(["same","unreadable"]);z.chmod(0o600)
    link=p/"link.gmdrev.age";link.symlink_to(a);create(link);link.unlink()
    os.link(a,link);create(a);link.unlink()
    # independent age output admitted in the other direction, with exact canonical bytes
    external=p/"external.gmdcat.age"
    def encrypt(data,dest):
        put(dest,subprocess.check_output([str(age),"-r",cat_recipient],input=data))
    encrypt(plaintext,external);assert inspect(external)["catalog"]==catalog;assert verify(path=external)["records_verified"]
    bad=p/"bad.gmdcat.age"
    for data in (raw[:-1],raw+b"x",raw[:-1]+bytes([raw[-1]^1]),plaintext):
        put(bad,data);inspect(bad,ok=False)
    encrypt(plaintext+b" ",bad);inspect(bad,ok=False)
    forged=json.loads(plaintext);forged.pop("catalog_sha256");forged["entries"][0]["name"]="../a.gmdrev.age";forged["catalog_sha256"]=sha(enc(forged))
    encrypt(enc(forged),bad);inspect(bad,ok=False)
    # a valid age-encrypted revision cannot masquerade as an encrypted catalog
    put(bad,a.read_bytes());inspect(bad,identity=rid,ok=False)
    # a valid plaintext manifest encrypted under age remains a different type
    plaincat=p/"plain.gmdcat";run("editor-catalog-create",plaincat,plain)
    encrypt(plaincat.read_bytes(),bad);inspect(bad,ok=False)
    run("editor-catalog-inspect",cat,ok=False)
    fd=os.open(p,os.O_RDONLY)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB);inspect(ok=False);create(a)
    finally:os.close(fd)
    assert not denied.exists() and not (p/"unsafe.gmdcat").exists()
    assert not list(p.glob(".goreemark-stage-*"))
    assert cat.read_bytes()==raw and src.read_bytes()==base and z.read_bytes()==saved
print("Encrypted catalog: standard age interoperability, separate identities, ciphertext pins, canonical/type/identity/collision/lock denial, no plaintext publication passed")
