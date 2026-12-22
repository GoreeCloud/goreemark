"""Independent synthetic CLI round trip and revision guard verification."""
import hashlib,json,pathlib,subprocess,sys,tempfile

binary=pathlib.Path(sys.argv[1]).resolve()
def run(*args,ok=True):
    r=subprocess.run([str(binary),*map(str,args)],capture_output=True,timeout=10)
    if ok:
        assert r.returncode==0,r.stderr
    else:
        assert r.returncode!=0 and not r.stdout
    return r.stdout
with tempfile.TemporaryDirectory(prefix="gmd-adoption-") as directory:
    p=pathlib.Path(directory)
    md=p/"original.md";gmd=p/"candidate.gmd";edit=p/"edited.gmd";pkg=p/"candidate.gmdx"
    source="# Family notes\r\n\r\nUnicode: café. **Example**.\r\n".encode()
    md.write_bytes(source)
    candidate=run("import-markdown",md)
    gmd.write_bytes(candidate)
    assert run("export-markdown",gmd)==source
    assert run("render",md)==run("render",gmd)
    rev=run("edit-revision",gmd).decode().strip()
    assert rev==hashlib.sha256(candidate).hexdigest()
    updated=candidate.replace(b"Example",b"Edited")
    edit.write_bytes(updated)
    assert run("edit-candidate",gmd,rev,edit)==updated
    run("edit-candidate",edit,rev,gmd,ok=False)
    pkg.write_bytes(run("pack",gmd))
    a=json.loads(run("preview-source",gmd))
    b=json.loads(run("preview-package",pkg))
    assert a["version"]==b["version"]==1 and a["document"]==b["document"]
    assert a["trust"]!=b["trust"]
    assert gmd.read_bytes()==candidate and md.read_bytes()==source
    md.write_bytes(b"```gmd:calc\nshow 1\n```\n")
    run("import-markdown",md,ok=False)
    run("preview-package",md,ok=False)
    run("preview-source",pkg,ok=False)
    edit.write_bytes(b"<!-- goreemark:0.1 -->\n<!-- gmd:meta\ntitle: Changed\n-->\n")
    run("edit-candidate",gmd,rev,edit,ok=False)
print("Independent adoption CLI: exact byte round trip, revision conflict, preview equivalence and no-output denial passed")
