"""Compare inert HTML output against externally supplied CommonMark 0.31.2 corpus.
Corpus: John MacFarlane and contributors, CC BY-SA 4.0.
https://spec.commonmark.org/0.31.2/spec.json. Not vendored or redistributed.
"""
import argparse, hashlib, json, pathlib, subprocess, tempfile
from html.parser import HTMLParser

SAFE_TAGS = {"p","h1","h2","h3","h4","h5","h6","blockquote","pre","code","ol","ul","li","em","strong","hr","br"}
class ActiveMarkup(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.active = False
    def handle_starttag(self, tag, attrs):
        if tag not in SAFE_TAGS:
            self.active = True
        if any(k.startswith("on") or k in {"href","src","srcset","style"} for k,_ in attrs):
            self.active = True

    def handle_comment(self, data):
        self.active = True
    def handle_decl(self, decl):
        self.active = True

class Tokens(HTMLParser):
    """Structural comparison; entity spellings in text are not significant."""
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.tokens = []
    def handle_starttag(self, tag, attrs):
        self.tokens.append(("start",tag,tuple(attrs)))
    def handle_endtag(self, tag):
        self.tokens.append(("end",tag))
    def handle_data(self, data):
        if self.tokens and self.tokens[-1][0] == "text":
            self.tokens[-1] = ("text",self.tokens[-1][1]+data)
        else:
            self.tokens.append(("text",data))
    def handle_comment(self, data):
        self.tokens.append(("comment",data))
    def handle_decl(self, decl):
        self.tokens.append(("decl",decl))

def tokens(html):
    p=Tokens();p.feed(html);p.close();return p.tokens

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("binary",type=pathlib.Path)
    ap.add_argument("corpus",type=pathlib.Path)
    ap.add_argument("--baseline",action="store_true",help="require the exact recorded safe-renderer classification counts")
    args=ap.parse_args()
    raw=args.corpus.read_bytes()
    if hashlib.sha256(raw).hexdigest() != "d431b29d97b6f73e69d547109cf5081578fac931e72afe95639ebe766c1b2a20":
        raise SystemExit("corpus digest mismatch")
    rows=json.loads(raw)
    if len(rows)!=652 or {x["example"] for x in rows}!=set(range(1,653)):
        raise SystemExit("unexpected corpus shape")
    counts={"exact":0,"equivalent_html":0,"source_roundtrip":0,"policy_sensitive_difference":0,"unexpected":0,"rejected_control":0}
    unexpected=[]
    with tempfile.TemporaryDirectory() as temp:
        path=pathlib.Path(temp)/"input.md"
        for row in rows:
            md=row["markdown"]
            path.write_bytes(md.encode())
            p=subprocess.run([str(args.binary.resolve()),"render",str(path)],capture_output=True,timeout=5)
            if p.returncode:
                if any(ord(c)<32 and c not in "\t\r\n" or 127<=ord(c)<=159 for c in md):
                    counts["rejected_control"]+=1
                else:
                    counts["unexpected"]+=1;unexpected.append(row["example"])
                continue
            original=subprocess.run([str(args.binary.resolve()),"source",str(path)],capture_output=True,timeout=5)
            if original.returncode or original.stdout!=md.encode():
                counts["unexpected"]+=1;unexpected.append(row["example"]);continue
            counts["source_roundtrip"]+=1
            output=p.stdout.decode()
            if "<body>\n" not in output or not output.endswith("</body></html>\n"):
                counts["unexpected"]+=1;unexpected.append(row["example"]);continue
            body=output.split("<body>\n",1)[1].removesuffix("</body></html>\n")
            actual=ActiveMarkup();actual.feed(body)
            if actual.active:
                counts["unexpected"]+=1;unexpected.append(row["example"]);continue
            if body==row["html"]:
                counts["exact"]+=1;continue
            if tokens(body)==tokens(row["html"]):
                counts["equivalent_html"]+=1;continue
            # Broad policy-sensitive category, not a proof of correct rendering.
            parser=ActiveMarkup();parser.feed(row["html"])
            if parser.active or row["section"] in ("HTML blocks","Raw HTML"):
                counts["policy_sensitive_difference"]+=1
            else:
                counts["unexpected"]+=1;unexpected.append(row["example"])
    print(json.dumps({"corpus_sha256":hashlib.sha256(raw).hexdigest(),"cases":len(rows),"counts":counts,"unexpected_examples":unexpected}))
    baseline={"exact":428,"equivalent_html":21,"source_roundtrip":652,"policy_sensitive_difference":203,"unexpected":0,"rejected_control":0}
    return int(bool(unexpected) or (args.baseline and counts!=baseline))
if __name__=="__main__":
    raise SystemExit(main())
