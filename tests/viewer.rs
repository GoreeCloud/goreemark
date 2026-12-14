use goreemark::{
    package::{pack, Package},
    viewer::{model, Viewer},
    Document,
};
const SRC:&str="<!-- goreemark:0.1 -->\n# Heading\n\nText [label](https://example.com) ![alt](file:///tmp/x)\n\n```gmd:progress\nlabel: Work\nvalue: 2\nmax: 3\n```\n\n```gmd:form\ntitle: First\ninput integer x | X | 0 | 10 | 2\nshow x * 2\n```\n\n```gmd:form\ntitle: Second\ninput checkbox y | Y | false\nshow y\n```\n";
#[test]
fn source_order_and_isolated_sessions() {
    let d = Document::parse(SRC.as_bytes()).unwrap();
    let mut v = Viewer::new(&d, None).unwrap();
    let initial = v.initial();
    let blocks = initial["document"]["blocks"].as_array().unwrap();
    assert_eq!(
        blocks
            .iter()
            .map(|x| x["kind"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["heading", "text", "progress", "form", "form"]
    );
    assert_eq!(blocks[1]["text"], "Text label [Image: alt]");
    assert_eq!(initial["selected"], 0);
    assert_eq!(
        v.request(br#"{"op":"select","index":1}"#).unwrap()["outputs"][0]["value"],
        "4"
    );
    assert_eq!(
        v.request(br#"{"op":"set","name":"x","value":"5"}"#)
            .unwrap()["outputs"][0]["value"],
        "10"
    );
    assert_eq!(
        v.request(br#"{"op":"select","index":2}"#).unwrap()["outputs"][0]["value"],
        "false"
    );
    assert_eq!(
        v.request(br#"{"op":"set","name":"y","value":"true"}"#)
            .unwrap()["outputs"][0]["value"],
        "true"
    );
    assert_eq!(
        v.request(br#"{"op":"select","index":1}"#).unwrap()["outputs"][0]["value"],
        "10"
    );
    let invalid = v.request(br#"{"op":"select","index":3}"#).unwrap();
    assert_eq!(invalid["ok"], false);
    assert_eq!(invalid["selected"], 1);
    assert_eq!(
        v.request(br#"{"op":"select","index":0}"#).unwrap()["selected"],
        0
    );
    assert_eq!(
        v.request(br#"{"op":"set","name":"x","value":"1"}"#)
            .unwrap()["ok"],
        false
    );
}
#[test]
fn package_media_exact_context_and_fallback() {
    let s = "<!-- goreemark:0.1 -->\n```gmd:image\nresource: sample.png\nalt: Pixel\n```\n";
    let d = Document::parse(s.as_bytes()).unwrap();
    assert!(model(&d, None).unwrap()["blocks"][0]["data"].is_null());
    let mut bytes = Vec::new();
    {
        let mut e = png::Encoder::new(&mut bytes, 1, 1);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        w.write_image_data(&[255, 0, 0]).unwrap();
        w.finish().unwrap();
    }
    let p = Package::open(&pack(s.as_bytes(), &[("sample.png", &bytes)]).unwrap()).unwrap();
    let m = model(&d, Some(&p)).unwrap();
    assert_eq!(m["blocks"][0]["width"], 1);
    assert!(m["blocks"][0]["data"]
        .as_str()
        .unwrap()
        .starts_with("iVBOR"));
    let other = Document::parse(SRC.as_bytes()).unwrap();
    assert!(model(&other, Some(&p)).is_err());
    let p = Package::open(&pack(s.as_bytes(), &[]).unwrap()).unwrap();
    assert!(model(&d, Some(&p)).is_err());
}
#[test]
fn block_limit() {
    let s = "paragraph\n\n".repeat(2049);
    let d = Document::parse(s.as_bytes()).unwrap();
    assert!(model(&d, None).is_err());
}

#[test]
fn inline_runs_preserve_nested_styles_and_literal_markup() {
    let src = b"<!-- goreemark:0.1 -->\n**bold *both*** ~~strike~~ `code` &lt;img src=x&gt; [label](https://example.invalid)\n";
    let d = Document::parse(src).unwrap();
    let m = model(&d, None).unwrap();
    let b = &m["blocks"][0];
    let runs = b["runs"].as_array().unwrap();
    assert!(runs
        .iter()
        .any(|r| r["text"] == "both" && r["bold"] == true && r["italic"] == true));
    assert!(runs
        .iter()
        .any(|r| r["text"] == "strike" && r["strike"] == true));
    assert!(runs
        .iter()
        .any(|r| r["text"] == "code" && r["code"] == true));
    assert!(b["text"].as_str().unwrap().contains("<img src=x>"));
    assert!(!m.to_string().contains("https://example.invalid"));
    assert_eq!(
        runs.iter()
            .map(|r| r["text"].as_str().unwrap())
            .collect::<String>(),
        b["text"].as_str().unwrap()
    );
}
#[test]
fn inline_run_limit_is_bounded() {
    let source = "**a** ".repeat(4200);
    let d = Document::parse(source.as_bytes()).unwrap();
    assert!(model(&d, None).is_err());
}
