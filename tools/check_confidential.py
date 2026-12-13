"""Independent age CLI interoperability; synthetic disposable identities only."""
import os
import pathlib
import subprocess
import sys
import tempfile

def main():
    binary=pathlib.Path(sys.argv[1]).resolve()
    age=pathlib.Path(sys.argv[2]).resolve()
    keygen=pathlib.Path(sys.argv[3]).resolve()
    doc=pathlib.Path(__file__).resolve().parents[1]/"examples/budget.gmd"
    env=dict(os.environ)
    env.pop("SSH_AUTH_SOCK",None)
    env.pop("SSH_AGENT_PID",None)
    def run(*args,input=None,check=True):
        return subprocess.run([str(x) for x in args],input=input,capture_output=True,check=check,timeout=15,env=env)
    def gmd(*args,check=True):return run(binary,*args,check=check)
    def deny(*args):
        r=gmd(*args,check=False)
        assert r.returncode and not r.stdout
    with tempfile.TemporaryDirectory(prefix="gmdx-age-test-") as tmp:
        root=pathlib.Path(tmp)
        keys=[root/n for n in ["primary","recovery","wrong"]]
        for k in keys:
            run(keygen,"-o",k)
            k.chmod(0o600)
        recipients=[run(keygen,"-y",k).stdout.decode().strip() for k in keys]
        resource=root/"data.bin"
        resource.write_bytes(bytes(range(256))*800)
        package=root/"example.gmdx"
        payload=gmd("pack",doc,f"data.bin={resource}").stdout
        package.write_bytes(payload)
        encrypted=root/"example.gmdx.age"
        ciphertext=gmd("package-encrypt",package,*recipients[:2]).stdout
        encrypted.write_bytes(ciphertext)
        assert ciphertext!=gmd("package-encrypt",package,*recipients[:2]).stdout
        for key in keys[:2]:
            assert run(age,"-d","-i",key,input=ciphertext).stdout==payload
            assert gmd("package-decrypt",encrypted,key).stdout==payload
        deny("package-decrypt",encrypted,keys[2])
        external=run(age,"-r",recipients[0],"-r",recipients[1],input=payload).stdout
        encrypted.write_bytes(external)
        assert gmd("package-decrypt",encrypted,keys[1]).stdout==payload
        assert gmd("package-decrypt-get",encrypted,keys[0],"resources/data.bin").stdout==resource.read_bytes()
        assert gmd("package-decrypt-render",encrypted,keys[0]).stdout==gmd("package-render",package).stdout
        signing=root/"sign-test"
        run("ssh-keygen","-q","-t","ed25519","-N","","-f",signing)
        sig=root/"example.gmdx.sig"
        sig.write_bytes(run("ssh-keygen","-Y","sign","-f",signing,"-n","goreemark-gmdx-v1","-O","hashalg=sha512",input=payload).stdout)
        pub=signing.with_suffix(".pub")
        assert gmd("package-decrypt-auth-render",encrypted,keys[0],sig,pub).stdout==gmd("package-render",package).stdout
        modified=gmd("pack",doc).stdout
        encrypted.write_bytes(run(age,"-r",recipients[0],input=modified).stdout)
        deny("package-decrypt-auth-render",encrypted,keys[0],sig,pub)
        for bad in [external[:-1],external+b"x",external[:-1]+bytes([external[-1]^1]),payload]:
            encrypted.write_bytes(bad)
            deny("package-decrypt-render",encrypted,keys[0])
        encrypted.write_bytes(external)
        keys[0].chmod(0o644)
        if os.name=="posix":deny("package-decrypt",encrypted,keys[0])
        keys[0].chmod(0o600)
        deny("package-encrypt",package,recipients[0],recipients[0])
    print("Independent age encryption/decryption, recovery, tamper denial and authenticated rendering passed")
if __name__=="__main__":main()
