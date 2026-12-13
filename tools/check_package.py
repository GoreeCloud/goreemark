"""Independent Python ZIP reader and command-line roundtrip for synthetic fixture."""
import hashlib
import pathlib
import subprocess
import sys
import tempfile
import zipfile

def main():
    binary=pathlib.Path(sys.argv[1]).resolve()
    root=pathlib.Path(__file__).resolve().parents[1]
    doc=root/"examples/budget.gmd"
    resource=root/"examples/package-note.txt"
    def run(*args):
        return subprocess.run([str(binary),*map(str,args)],check=True,capture_output=True,timeout=10).stdout
    with tempfile.TemporaryDirectory() as t:
        archive=pathlib.Path(t)/"example.gmdx"
        first=run("pack",doc,f"note.txt={resource}")
        assert first==run("pack",doc,f"note.txt={resource}")
        archive.write_bytes(first)
        with zipfile.ZipFile(archive) as z:
            assert z.namelist()==["manifest.txt","document.gmd","resources/note.txt"]
            assert z.testzip() is None
            assert all(i.compress_type==zipfile.ZIP_STORED for i in z.infolist())
            payloads={"document.gmd":doc.read_bytes(),"resources/note.txt":resource.read_bytes()}
            expected=b"gmdx:1\n"+b"".join(f"{hashlib.sha256(data).hexdigest()} {len(data)} {name}\n".encode() for name,data in sorted(payloads.items()))
            assert z.read("manifest.txt")==expected
            for name,data in payloads.items():
                assert z.read(name)==data
                assert run("package-get",archive,name)==data
        assert run("package-verify",archive).startswith(b"valid gmdx:1")
        assert run("package-render",archive)==run("render",doc)
        print("GMDX independent ZIP/manifest/readback check passed",len(first),hashlib.sha256(first).hexdigest())
if __name__=="__main__":
    main()
