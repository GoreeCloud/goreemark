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

const TABLE: &str = "<!-- goreemark:0.1 -->\nBefore\n\n| Topic | **Status** | N |\n|:--|:-:|--:|\n| `a\\|b` | *Started* [x](https://example.invalid) | 1 |\n| short |\n| one | two | 3 | extra |\n| &lt;img src=x&gt; | ~~old~~ | ![alt](file:///x) |\n\nAfter\n";
#[test]
fn markdown_table_is_a_typed_table() {
    let d = Document::parse(TABLE.as_bytes()).unwrap();
    let m = model(&d, None).unwrap();
    let b = m["blocks"].as_array().unwrap();
    assert_eq!(
        b.iter()
            .map(|x| x["kind"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["text", "table", "text"]
    );
    let t = &b[1];
    assert_eq!(t["title"], "");
    assert_eq!(t["headers"], serde_json::json!(["Topic", "Status", "N"]));
    assert_eq!(t["align"], serde_json::json!(["left", "center", "right"]));
    // Short rows are padded and extra cells dropped, as in GitHub tables.
    assert_eq!(
        t["rows"],
        serde_json::json!([
            ["a|b", "Started x", "1"],
            ["short", "", ""],
            ["one", "two", "3"],
            ["<img src=x>", "old", "[Image: alt]"]
        ])
    );
    assert_eq!(t["header_runs"][1][0]["bold"], true);
    assert_eq!(t["row_runs"][0][0][0]["code"], true);
    assert_eq!(t["row_runs"][0][1][0]["italic"], true);
    assert_eq!(t["row_runs"][3][1][0]["strike"], true);
    // Styles never leak into the next cell, and runs always match the plain text.
    assert_eq!(t["row_runs"][0][2][0]["italic"], false);
    let rows = t["rows"].as_array().unwrap();
    for (row, runs) in rows.iter().zip(t["row_runs"].as_array().unwrap()) {
        let (row, runs) = (row.as_array().unwrap(), runs.as_array().unwrap());
        assert_eq!((row.len(), runs.len()), (3, 3));
        for (cell, runs) in row.iter().zip(runs) {
            let joined: String = runs
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["text"].as_str().unwrap())
                .collect();
            assert_eq!(cell, &joined);
        }
    }
    let text = m.to_string();
    assert!(!text.contains("example.invalid") && !text.contains("file:"));
}
#[test]
fn markdown_tables_keep_their_place() {
    let kinds = |s: &str| {
        let s = format!("<!-- goreemark:0.1 -->\n{s}");
        let d = Document::parse(s.as_bytes()).unwrap();
        let m = model(&d, None).unwrap();
        let blocks = m["blocks"].as_array().unwrap().clone();
        blocks
            .iter()
            .map(|b| {
                format!(
                    "{}:{}",
                    b["kind"].as_str().unwrap(),
                    b["text"].as_str().unwrap_or("")
                )
            })
            .collect::<Vec<_>>()
    };
    let table = "| a |\n|---|\n| b |\n";
    assert_eq!(
        kinds(&format!("# H\n{table}\n{table}")),
        ["heading:H", "table:", "table:"]
    );
    assert_eq!(
        kinds("- item\n\n  | a |\n  |---|\n  | b |\n- next\n"),
        ["text:• item", "table:", "text:• next"]
    );
    assert_eq!(
        kinds("> | a |\n> |---|\n> | b |\n\nend\n"),
        ["table:", "text:end"]
    );
    // A header without rows is still shown.
    let d = Document::parse(b"<!-- goreemark:0.1 -->\n| a | |\n|---|---|\n").unwrap();
    let m = model(&d, None).unwrap();
    assert_eq!(m["blocks"][0]["headers"], serde_json::json!(["a", ""]));
    assert_eq!(m["blocks"][0]["rows"], serde_json::json!([]));
    // Without the profile marker, pipes stay ordinary text.
    let d = Document::parse(table.as_bytes()).unwrap();
    assert_eq!(model(&d, None).unwrap()["blocks"][0]["kind"], "text");
}
#[test]
fn markdown_table_cells_are_bounded() {
    let wide = |columns: usize, rows: usize| {
        format!(
            "<!-- goreemark:0.1 -->\n|{}\n|{}\n{}",
            "a|".repeat(columns),
            "-|".repeat(columns),
            "|x\n".repeat(rows)
        )
    };
    let check = |s: String| {
        let d = Document::parse(s.as_bytes()).unwrap();
        model(&d, None).is_ok()
    };
    assert!(check(wide(64, 127)));
    assert!(!check(wide(64, 128)));
    // The parser's own event limit refuses this one earlier.
    assert!(Document::parse(wide(1000, 1000).as_bytes()).is_err());
    // The limit covers the whole document, not each table.
    assert!(!check(wide(64, 100) + "\n" + &wide(64, 100)));
}
