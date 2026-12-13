"""Independent process protocol test for the native host bridge."""
import json,pathlib,subprocess,sys,tempfile

def main():
    binary=pathlib.Path(sys.argv[1]).resolve()
    doc=pathlib.Path(__file__).resolve().parents[1]/"examples/reactive-budget.gmd"
    commands=[
        {"op":"set","name":"quantity","value":"6"},
        {"op":"set","name":"discount","value":"true"},
        {"op":"set","name":"plan","value":"plus"},
        {"op":"set","name":"note","value":"<b>literal</b>"},
        {"op":"set","name":"quantity","value":"0"},
        {"op":"show"},
        {"op":"reset"},
        {"op":"quit"},
    ]
    def run(path,data,index=1):
        return subprocess.run([str(binary),"form-host",str(path),str(index)],input=data,capture_output=True,timeout=10)
    raw=b"".join(json.dumps(x).encode()+b"\n" for x in commands)
    result=run(doc,raw)
    assert result.returncode==0 and not result.stderr
    replies=[json.loads(line) for line in result.stdout.splitlines()]
    assert len(replies)==8 and all(r["version"]==1 for r in replies)
    first=replies[0]
    assert [x["constraints"]["kind"] for x in first["schema"]["fields"]]==["integer","slider","checkbox","choice","text"]
    assert replies[1]["outputs"][0]["value"]=="15000"
    assert replies[2]["outputs"][0]["value"]=="14500"
    assert replies[3]["outputs"][2]["value"]=="Plus plan"
    assert replies[4]["outputs"][3]["value"]=="<b>literal</b>"
    assert not replies[5]["ok"] and replies[5]["outputs"]==replies[4]["outputs"]==replies[6]["outputs"]
    assert replies[7]["outputs"]==first["outputs"]
    for bad in [b"x"*4097+b"\n",b'{"op":"show"}']:
        r=run(doc,bad)
        assert r.returncode and len(r.stdout.splitlines())==1
    r=run(doc,b"",2);assert r.returncode and not r.stdout
    with tempfile.TemporaryDirectory() as t:
        fixture=pathlib.Path(t)/"bad.gmd"
        fixture.write_text("not a form")
        r=run(fixture,b"");assert r.returncode and not r.stdout
    print("Independent native host JSON-lines protocol and rollback passed")
if __name__=="__main__":main()
