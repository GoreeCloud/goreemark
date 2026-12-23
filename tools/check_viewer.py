"""Independent typed viewer admission and state preservation test."""
import json,os,pathlib,subprocess,sys,tempfile
from check_media import fixture
def main():
    binary=pathlib.Path(sys.argv[1]).resolve()
    doc=pathlib.Path(__file__).resolve().parents[1]/"examples/native-viewer.gmd"
    env=dict(os.environ);env.pop("SSH_AUTH_SOCK",None);env.pop("SSH_AGENT_PID",None)
    def run(*a,input=None,check=True):
        return subprocess.run([str(x) for x in a],input=input,capture_output=True,check=check,timeout=15,env=env)
    commands=[{"op":"select","index":1},{"op":"set","name":"x","value":"5"},{"op":"select","index":2},{"op":"set","name":"y","value":"true"},{"op":"select","index":1},{"op":"select","index":0},{"op":"quit"}]
    data=b"".join(json.dumps(x).encode()+b"\n" for x in commands)
    def view(*args):
        return [json.loads(x) for x in run(binary,*args,input=data).stdout.splitlines()]
    plain=view("viewer-host",doc)
    assert plain[0]["document"]["form_count"]==2 and "not authenticated" in plain[0]["trust"]
    assert plain[1]["outputs"][0]["value"]=="4" and plain[5]["outputs"][0]["value"]=="10"
    assert plain[4]["outputs"][0]["value"]=="true" and plain[6]["selected"]==0
    assert "https://example.invalid" not in json.dumps(plain[0])
    table=next(b for b in plain[0]["document"]["blocks"] if b["kind"]=="table")
    assert table["headers"]==["Topic","Status","Pages"] and table["rows"]==[["Reading","Started","12"],["Writing","Next","3"]]
    assert table["align"]==["left","center","right"] and table["row_runs"][0][0][0]["code"]
    assert all("data" not in b for b in plain[0]["document"]["blocks"])
    with tempfile.TemporaryDirectory() as t:
        root=pathlib.Path(t);p=root/"viewer.gmdx";png=root/"sample.png";png.write_bytes(fixture())
        payload=run(binary,"pack",doc,f"sample.png={png}").stdout;p.write_bytes(payload)
        packaged=view("viewer-package-host",p)
        image=next(b for b in packaged[0]["document"]["blocks"] if b["kind"]=="image")
        assert image["data"].startswith("iVBOR") and image["width"]==2
        key=root/"test-key";run("ssh-keygen","-q","-t","ed25519","-N","","-f",key)
        sig=root/"test.sig";sig.write_bytes(run("ssh-keygen","-Y","sign","-f",key,"-n","goreemark-gmdx-v1","-O","hashalg=sha512",input=payload).stdout)
        pub=key.with_suffix(".pub")
        signed=view("viewer-auth-host",p,sig,pub)
        assert signed[0]["trust"].startswith("Authenticated signer SHA256:")
        assert signed[0]["document"]==packaged[0]["document"]
        p.write_bytes(run(binary,"pack",doc).stdout)
        for args in [("viewer-auth-host",p,sig,pub),("viewer-package-host",p)]:
            r=run(binary,*args,input=b"",check=False);assert r.returncode and not r.stdout
    print("Independent viewer model, package media, explicit signature trust and form navigation passed")
if __name__=="__main__":main()
