"""Synthetic source-bearing diff checks; exact line reconstruction and bounds."""
import hashlib,json,pathlib,subprocess,sys,tempfile
b=pathlib.Path(sys.argv[1]).resolve()
def run(*args,data=b"",ok=True):
    r=subprocess.run([str(b),*map(str,args)],input=data,capture_output=True,timeout=15)
    if ok: assert r.returncode==0,r.stderr;return json.loads(r.stdout)
    assert r.returncode!=0 and not r.stdout
with tempfile.TemporaryDirectory(prefix="gmd-diff-") as tmp:
    p=pathlib.Path(tmp)
    marker=b"<!-- goreemark:0.1 -->\n"
    original=marker+b"alpha\nold\nshared\nremove\nend\n"
    src=p/"src.gmd";src.write_bytes(original)
    rev=hashlib.sha256(original).hexdigest()
    def snapshot(name,data):
        f=p/(name+".gmdrev")
        run("editor-revision-snapshot",src,rev,f,data=data)
        return f
    left=snapshot("left",original)
    updated=marker+b"alpha\nnew <b>literal</b>\nshared\ninsert\nend\n"
    right=snapshot("right",updated)
    d=run("editor-revision-diff",left,right)
    assert d["detail"]=="complete" and not d["identical"]
    assert [r["kind"] for r in d["rows"]]==["removed","added","equal","removed","added"]
    def reconstruct(side):
        endings={"LF":"\n","CRLF":"\r\n","none":""}
        return "".join(r["text"]+endings[r["ending"]] for r in d["rows"] if r[side] is not None)
    assert reconstruct("left")=="old\nshared\nremove\n"
    assert reconstruct("right")=="new <b>literal</b>\nshared\ninsert\n"
    assert d["rows"][0]["left"]==3 and d["rows"][1]["right"]==3
    assert run("editor-revision-diff",left,left)["rows"]==[]
    no_final=snapshot("no-final",original[:-1])
    assert run("editor-revision-diff",left,no_final)["rows"][-1]["ending"]=="none"
    big=snapshot("big",marker+b"z\n"*600)
    large=run("editor-revision-diff",left,big)
    assert large["detail"]=="summary-only" and large["rows"]==[]
    bad=p/"bad.gmdrev";bad.write_bytes(b"bad")
    run("editor-revision-diff",left,bad,ok=False)
    assert src.read_bytes()==original
    assert "rows" not in run("editor-revision-compare",left,right)
print("Visual diff: exact reconstruction, literal text, multiple changes, identical/no-final-newline, bounded fallback and malformed denial passed")
