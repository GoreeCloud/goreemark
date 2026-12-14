"""Validate proposed file routing in a private temporary MIME database only."""
import pathlib, subprocess, tempfile, shutil, xml.etree.ElementTree as ET
from fnmatch import fnmatchcase
root=pathlib.Path(__file__).resolve().parents[1]
src=root/"integration/freedesktop/goreemark.xml"
expected={
    "*.gmd":"application/vnd.goreecloud.goreemark",
    "*.gmdx":"application/vnd.goreecloud.goreemark.package",
    "*.gmdx.age":"application/vnd.goreecloud.goreemark.encrypted",
    "*.gmdx.sig":"application/vnd.goreecloud.goreemark.signature",
}
ns={"m":"http://www.freedesktop.org/standards/shared-mime-info"}
tree=ET.parse(src)
assert not tree.findall(".//m:magic",ns)
assert {g.attrib["pattern"]:t.attrib["type"] for t in tree.findall("m:mime-type",ns) for g in t.findall("m:glob",ns)}==expected
with tempfile.TemporaryDirectory(prefix="gmd-mime-test-") as t:
    db=pathlib.Path(t)/"mime";(db/"packages").mkdir(parents=True)
    shutil.copyfile(src,db/"packages/goreemark.xml")
    subprocess.run(["update-mime-database",str(db)],check=True,capture_output=True,timeout=15)
    entries=[line.split(":",2) for line in (db/"globs2").read_text().splitlines() if line and not line.startswith("#")]
    assert {pattern:mime for _,mime,pattern in entries}==expected
    for name,kind in [("Example.GMD","*.gmd"),("a.gmdx","*.gmdx"),("x.GMDX.AGE","*.gmdx.age"),("x.gmdx.sig","*.gmdx.sig")]:
        matches=[mime for _,mime,pat in entries if fnmatchcase(name.lower(),pat)]
        assert matches==[expected[kind]]
    for name in ["x.md","x.pdf","x.zip","x.age","x.sig","x.gmdx.age.bak","x.gmd.pdf"]:
        assert not any(fnmatchcase(name,pat) for _,_,pat in entries)
print("Private MIME database generation and 11 routing fixtures passed; no system registration")
