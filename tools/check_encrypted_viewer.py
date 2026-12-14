"""Synthetic encrypted viewer interoperability and denial checks."""
import json, os, pathlib, subprocess, sys, tempfile
from check_media import fixture
def main():
    binary=pathlib.Path(sys.argv[1]).resolve()
    age_keygen=pathlib.Path(sys.argv[2]).resolve()
    doc=pathlib.Path(__file__).resolve().parents[1]/"examples/native-viewer.gmd"
    env=dict(os.environ);env.pop("SSH_AUTH_SOCK",None);env.pop("SSH_AGENT_PID",None)
    def run(*a,input=None,check=True):
        return subprocess.run([str(x) for x in a],input=input,capture_output=True,check=check,timeout=20,env=env)
    request=b'{"op":"select","index":1}\n{"op":"set","name":"x","value":"5"}\n{"op":"quit"}\n'
    def view(*a):return [json.loads(l) for l in run(binary,*a,input=request).stdout.splitlines()]
    def deny(*a):
        r=run(binary,*a,input=request,check=False)
        assert r.returncode and not r.stdout
    with tempfile.TemporaryDirectory() as t:
        root=pathlib.Path(t);p=root/"fixture.gmdx";img=root/"sample.png";img.write_bytes(fixture())
        payload=run(binary,"pack",doc,f"sample.png={img}").stdout;p.write_bytes(payload)
        clear=view("viewer-package-host",p)
        identity=root/"identity";wrong=root/"wrong"
        for k in [identity,wrong]:
            run(age_keygen,"-o",k);k.chmod(0o600)
        recipient=run(age_keygen,"-y",identity).stdout.decode().strip()
        encrypted=root/"fixture.age";cipher=run(binary,"package-encrypt",p,recipient).stdout;encrypted.write_bytes(cipher)
        result=view("viewer-decrypt-host",encrypted,identity)
        assert result[0]["trust"]=="Decrypted package (sender not authenticated)"
        assert result[0]["document"]==clear[0]["document"] and result[2]["outputs"][0]["value"]=="10"
        key=root/"test-key";run("ssh-keygen","-q","-t","ed25519","-N","","-f",key)
        sig=root/"signature";sig.write_bytes(run("ssh-keygen","-Y","sign","-f",key,"-n","goreemark-gmdx-v1","-O","hashalg=sha512",input=payload).stdout)
        pub=key.with_suffix(".pub")
        signed=view("viewer-decrypt-auth-host",encrypted,identity,sig,pub)
        assert signed[0]["trust"].startswith("Decrypted package · Authenticated signer SHA256:")
        assert signed[0]["document"]==clear[0]["document"]
        deny("viewer-decrypt-host",encrypted,wrong)
        deny("viewer-decrypt-auth-host",encrypted,identity,root/"missing",pub)
        for bad in [cipher[:-1],cipher+b"x",cipher[:-1]+bytes([cipher[-1]^1])]:
            encrypted.write_bytes(bad);deny("viewer-decrypt-host",encrypted,identity)
        encrypted.write_bytes(cipher)
        identity.chmod(0o644)
        if os.name=="posix":deny("viewer-decrypt-host",encrypted,identity)
        identity.chmod(0o600)
        modified=root/"modified.gmd";modified.write_bytes(doc.read_bytes()+b"\nDifferent text.\n")
        p.write_bytes(run(binary,"pack",modified,f"sample.png={img}").stdout)
        encrypted.write_bytes(run(binary,"package-encrypt",p,recipient).stdout)
        deny("viewer-decrypt-auth-host",encrypted,identity,sig,pub)
    print("Encrypted viewer admission, separate signer trust and no-output denial passed")
if __name__=="__main__":main()
