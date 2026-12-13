"""Independent synthetic PNG, CLI package admission and HTML checks."""
import base64
import pathlib
import struct
import subprocess
import sys
import tempfile
import zlib
from html.parser import HTMLParser

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

def fixture():
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 2, 2, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"\x00\xff\x00\x00\x00\x00\xff\x00\x00\x00\xff\xff\x00\x00"))
            + chunk(b"IEND", b""))

class Inspect(HTMLParser):
    def __init__(self):
        super().__init__()
        self.images = []
        self.csp = ""
        self.unsafe = []
    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "img":
            self.images.append(a)
        if tag == "meta" and a.get("http-equiv") == "Content-Security-Policy":
            self.csp = a.get("content", "")
        if tag in {"script", "iframe", "object", "form", "svg"} or any(k.startswith("on") for k in a):
            self.unsafe.append(tag)

def main():
    binary=pathlib.Path(sys.argv[1]).resolve()
    doc=pathlib.Path(__file__).resolve().parents[1]/"examples/embedded-image.gmd"
    def run(*args,check=True):
        return subprocess.run([str(binary),*map(str,args)],capture_output=True,check=check,timeout=10)
    with tempfile.TemporaryDirectory() as tmp:
        root=pathlib.Path(tmp)
        resource=root/"sample.png"
        resource.write_bytes(fixture())
        package=root/"example.gmdx"
        package.write_bytes(run("pack",doc,f"sample.png={resource}").stdout)
        html=run("package-render",package).stdout
        parser=Inspect()
        parser.feed(html.decode())
        assert len(parser.images)==1 and not parser.unsafe
        assert "img-src data:" in parser.csp and "default-src 'none'" in parser.csp
        image=parser.images[0]
        assert image["alt"]=="A red and blue checkerboard"
        assert image["width"]=="2" and image["height"]=="2"
        assert image["src"].startswith("data:image/png;base64,")
        raw=base64.b64decode(image["src"].split(",",1)[1],validate=True)
        assert raw[:8]==b"\x89PNG\r\n\x1a\n"
        assert struct.unpack(">II",raw[16:24])==(2,2)
        assert run("package-get",package,"resources/sample.png").stdout==resource.read_bytes()
        assert run("package-get",package,"document.gmd").stdout==doc.read_bytes()
        assert b"<img" not in run("render",doc).stdout
        package.write_bytes(run("pack",doc).stdout)
        denied=run("package-render",package,check=False)
        assert denied.returncode!=0 and not denied.stdout
        resource.write_bytes(b"<svg onload='x'/>")
        package.write_bytes(run("pack",doc,f"sample.png={resource}").stdout)
        denied=run("package-render",package,check=False)
        assert denied.returncode!=0 and not denied.stdout
        print("Independent media CLI and PNG checks passed")
if __name__=="__main__":
    main()
