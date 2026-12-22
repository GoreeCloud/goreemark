use goreemark::{host::Host, visual::Visual, Document};
#[test]
fn native_host_roundtrip_and_denial() {
    let d = Document::parse(include_bytes!("../examples/reactive-budget.gmd")).unwrap();
    let Visual::Form(f) = &d.visuals()[0].value else {
        panic!()
    };
    let mut h = Host::new(f);
    let first = h.initial();
    assert_eq!(first["version"], 1);
    assert_eq!(first["schema"]["fields"].as_array().unwrap().len(), 5);
    assert_eq!(first["outputs"][0]["value"], "10000");
    let changed = h
        .request(br#"{"op":"set","name":"quantity","value":"6"}"#)
        .unwrap();
    assert_eq!(changed["outputs"][0]["value"], "15000");
    let invalid = h
        .request(br#"{"op":"set","name":"quantity","value":"0"}"#)
        .unwrap();
    assert_eq!(invalid["ok"], false);
    assert_eq!(invalid["outputs"], changed["outputs"]);
    for raw in [
        br#"{"op":"set","name":"quantity","value":7}"#.as_slice(),
        br#"{"op":"reset","extra":true}"#,
        b"garbage",
    ] {
        let r = h.request(raw).unwrap();
        assert_eq!(r["ok"], false);
        assert_eq!(r["outputs"], changed["outputs"]);
    }
    let r = h.request(&vec![0; 4097]).unwrap();
    assert_eq!(r["ok"], false);
    let r = h.request(br#"{"op":"reset"}"#).unwrap();
    assert_eq!(r["outputs"], first["outputs"]);
    assert!(h.request(br#"{"op":"quit"}"#).is_none());
}
#[test]
fn exact_large_integer_output_and_plain_text() {
    let src=b"<!-- goreemark:0.1 -->\n```gmd:form\ntitle: <b>Test</b>\ninput text note | Label | 80 | <img src=x>\nshow 9223372036854775807\nshow note\n```";
    let d = Document::parse(src).unwrap();
    let Visual::Form(f) = &d.visuals()[0].value else {
        panic!()
    };
    let r = Host::new(f).initial();
    assert_eq!(r["outputs"][0]["value"], "9223372036854775807");
    assert_eq!(r["outputs"][1]["value"], "<img src=x>");
}
