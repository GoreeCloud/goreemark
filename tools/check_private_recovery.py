"""Independent standard age recovery interoperability with disposable fixtures."""
import hashlib,json,pathlib,subprocess,sys,tempfile
binary,age,keygen=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:])
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(a) for a in args],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr
    else: assert r.returncode!=0 and not r.stdout
    return r.stdout
with tempfile.TemporaryDirectory(prefix="gmd-private-recovery-") as t:
    root=pathlib.Path(t)
    ids=[root/"identity",root/"second",root/"wrong"]
    for k in ids: run(keygen,"-o",k); k.chmod(0o600)
    recipients=[run(keygen,"-y",k).decode().strip() for k in ids]
    original=b"<!-- goreemark:0.1 -->\n# Original\n"
    revision=hashlib.sha256(original).hexdigest()
    draft="invalid header\nSynthetic private draft café\n".encode()
    record=root/"draft.gmdrecover.age"
    assert json.loads(run(binary,"editor-checkpoint-encrypted",revision,record,*recipients[:2],data=draft))["saved"]
    cipher=record.read_bytes()
    assert cipher.startswith(b"age-encryption.org/v1\n") and draft not in cipher
    assert record.stat().st_mode&0o077==0
    assert set(root.iterdir())==set(ids+[record])
    for k in ids[:2]:
        result=json.loads(run(binary,"editor-recover-encrypted",record,k))
        assert result["source"].encode()==draft and result["revision"]==revision
    run(binary,"editor-recover-encrypted",record,ids[2],ok=False)
    plain=run(age,"-d","-i",ids[0],data=cipher)
    assert json.loads(plain)["draft"].encode()==draft
    external=root/"external.gmdrecover.age"
    external.write_bytes(run(age,"-r",recipients[0],data=plain))
    assert json.loads(run(binary,"editor-recover-encrypted",external,ids[0]))["source"].encode()==draft
    run(binary,"editor-recover",record,ok=False)
    run(binary,"package-decrypt",record,ids[0],ok=False)
    for i,bad in enumerate([cipher[:-1],cipher+b"x",cipher[:-1]+bytes([cipher[-1]^1])]):
        p=root/f"bad{i}.gmdrecover.age";p.write_bytes(bad);run(binary,"editor-recover-encrypted",p,ids[0],ok=False)
    external.write_bytes(run(age,"-r",recipients[0],data=plain+b" "))
    run(binary,"editor-recover-encrypted",external,ids[0],ok=False)
    ids[0].chmod(0o644);run(binary,"editor-recover-encrypted",record,ids[0],ok=False);ids[0].chmod(0o600)
    run(binary,"editor-checkpoint-encrypted",revision,record,recipients[0],data=draft,ok=False)
    for name,keys in [("invalid",["bad"]),("duplicate",[recipients[0]]*2)]:
        p=root/f"{name}.gmdrecover.age";run(binary,"editor-checkpoint-encrypted",revision,p,*keys,data=draft,ok=False);assert not p.exists()
    assert record.read_bytes()==cipher and not list(root.glob(".goreemark-stage-*"))
print("Encrypted recovery: independent age interoperability, two recipients, tamper/identity/profile/collision denial and no plaintext staging passed")
