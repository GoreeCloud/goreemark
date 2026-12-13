"""Independent CLI and fixed stylesheet CSP smoke."""
import base64,hashlib,pathlib,subprocess,sys,tempfile
from html.parser import HTMLParser
class Inspect(HTMLParser):
    def __init__(self):
        super().__init__(); self.csp="";self.classes=[];self.styles=[];self.in_style=False;self.unsafe=[]
    def handle_starttag(self,tag,attrs):
        a=dict(attrs)
        if tag=="meta" and a.get("http-equiv")=="Content-Security-Policy":self.csp=a.get("content","")
        if tag=="style":self.in_style=True;self.styles.append("")
        if "class" in a:self.classes.append(a["class"])
        if tag in {"script","iframe","object","form"} or any(k.startswith("on") or k=="style" for k in a):self.unsafe.append(tag)
    def handle_data(self,data):
        if self.in_style:self.styles[-1]+=data
    def handle_endtag(self,tag):
        if tag=="style":self.in_style=False
def main():
    binary=pathlib.Path(sys.argv[1]).resolve()
    doc=pathlib.Path(__file__).resolve().parents[1]/"examples/layouts.gmd"
    def run(*args,check=True):return subprocess.run([str(binary),*map(str,args)],capture_output=True,check=check,timeout=10)
    html=run("render",doc).stdout
    parser=Inspect();parser.feed(html.decode())
    assert len(parser.styles)==1 and not parser.unsafe
    expected=base64.b64encode(hashlib.sha256(parser.styles[0].encode()).digest()).decode()
    assert f"style-src 'sha256-{expected}'" in parser.csp and "unsafe-inline" not in parser.csp
    assert "gmd-columns gmd-two" in parser.classes and "gmd-grid gmd-three" in parser.classes
    assert parser.classes.count("gmd-panel")==6
    assert run("source",doc).stdout==doc.read_bytes()
    with tempfile.TemporaryDirectory() as t:
        pkg=pathlib.Path(t)/"layout.gmdx";pkg.write_bytes(run("pack",doc).stdout)
        assert run("package-render",pkg).stdout==html
        bad=pathlib.Path(t)/"bad.gmd";bad.write_text("<!-- goreemark:0.1 -->\n```gmd:card\ntitle: Test\ncss: display:none\n```\n")
        r=run("render",bad,check=False);assert r.returncode!=0 and not r.stdout
    print("Independent layout CLI, CSP and source roundtrip passed")
if __name__=="__main__":main()
