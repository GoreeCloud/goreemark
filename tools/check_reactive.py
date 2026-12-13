"""Independent CLI check of local typed forms and transactional session behavior."""
import pathlib
import subprocess
import sys
import tempfile

def main():
    binary=pathlib.Path(sys.argv[1]).resolve()
    doc=pathlib.Path(__file__).resolve().parents[1]/"examples/reactive-budget.gmd"
    def run(*args,check=True,input=None):
        return subprocess.run([str(binary),*map(str,args)],capture_output=True,check=check,input=input,timeout=10)
    initial=b'1: Integer(10000)\n2: Text("Within budget")\n3: Text("Basic plan")\n4: Text("Example")\n'
    assert run("react",doc,1).stdout==initial
    changed=run("react",doc,1,"quantity=6","discount=true","plan=plus","note=Cafe").stdout
    assert changed==b'1: Integer(14500)\n2: Text("Over budget")\n3: Text("Plus plan")\n4: Text("Cafe")\n'
    for args in [("quantity=0",),("quantity=3","quantity=4"),("discount=maybe",),("plan=other",),("unknown=x",)]:
        result=run("react",doc,1,*args,check=False)
        assert result.returncode and not result.stdout
    session=run("react-session",doc,1,input=b"set quantity=6\nset discount=true\nset quantity=0\nshow\nreset\nquit\n").stdout
    q6=b'1: Integer(15000)\n2: Text("Over budget")\n3: Text("Basic plan")\n4: Text("Example")\n'
    discounted=b'1: Integer(14500)\n2: Text("Over budget")\n3: Text("Basic plan")\n4: Text("Example")\n'
    assert session==initial+q6+discounted+b"error: form value out of range\n"+discounted+initial
    too_long=run("react-session",doc,1,input=b"x"*1025+b"\n",check=False)
    assert too_long.returncode and too_long.stdout==initial
    html=run("render",doc).stdout
    assert b"Static form preview (default values)" in html and b"<form" not in html and b"<input" not in html and b"<script" not in html
    assert run("source",doc).stdout==doc.read_bytes()
    with tempfile.TemporaryDirectory() as tmp:
        pkg=pathlib.Path(tmp)/"form.gmdx";pkg.write_bytes(run("pack",doc).stdout)
        assert run("package-render",pkg).stdout==html
        divisor=pathlib.Path(tmp)/"division.gmd"
        divisor.write_text("<!-- goreemark:0.1 -->\n```gmd:form\ntitle: Division\ninput integer x | X | 0 | 10 | 2\nshow 100 / x\n```\n")
        result=run("react-session",divisor,1,input=b"set x=0\nshow\nset x=4\nquit\n").stdout
        assert result==b"1: Integer(50)\nerror: form calculation: invalid or overflowing integer arithmetic\n1: Integer(50)\n1: Integer(25)\n"
    print("Independent reactive CLI and transactional session checks passed")
if __name__=="__main__":main()
