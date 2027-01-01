use goreemark::{page, Document, MARKER};
use serde_json::{json, Value};

fn read(source: &str) -> Value {
    serde_json::from_str(&page::answer(source.as_bytes(), false)).unwrap()
}
fn at<'a>(source: &'a str, block: &Value) -> &'a str {
    let [start, end] = [0, 1].map(|i| block["at"][i].as_u64().unwrap() as usize);
    &source[start..end]
}
fn plain(runs: &Value) -> String {
    runs.as_array()
        .unwrap()
        .iter()
        .map(|r| r["t"].as_str().unwrap())
        .collect()
}

#[test]
fn headings_text_and_links_keep_their_place() {
    let source = format!("{MARKER}\n<!-- gmd:meta\ntitle: Plan\n-->\n# Größe & *more*\n\nSee [the **plan**](Floor%20plan.pdf), <https://example.org> or [this](javascript:alert(1)).\nNext  \nline &amp; end\n");
    let page = read(&source);
    assert_eq!(page["title"], "Plan");
    assert_eq!(page["goreemark"], true);
    let blocks = page["blocks"].as_array().unwrap();
    assert_eq!(
        (&blocks[0]["kind"], &blocks[0]["level"]),
        (&json!("heading"), &json!(1))
    );
    assert_eq!(at(&source, &blocks[0]).trim_end(), "# Größe & *more*");
    assert_eq!(
        blocks[0]["runs"],
        json!([{"t":"Größe & "},{"t":"more","i":true}])
    );
    let runs = blocks[1]["runs"].as_array().unwrap();
    assert_eq!(
        plain(&blocks[1]["runs"]),
        "See the plan, https://example.org or this. Next\nline & end"
    );
    assert_eq!(runs[1], json!({"t":"the ","a":"Floor%20plan.pdf"}));
    assert_eq!(runs[2], json!({"t":"plan","b":true,"a":"Floor%20plan.pdf"}));
    assert_eq!(runs[4]["a"], "https://example.org");
    assert!(!page.to_string().contains("javascript"));
}

#[test]
fn only_harmless_addresses_lead_somewhere() {
    for (to, kept) in [
        ("https://a.example/x?y#z", true),
        ("HTTP://a.example", true),
        ("mailto:a@example.org", true),
        ("Notes/Plan.md#part", true),
        ("#part", true),
        ("a/b:c", true),
        ("javascript:x", false),
        ("JavaScript:x", false),
        ("data:text/html,x", false),
        ("file:///etc/passwd", false),
        ("//evil.example", false),
        ("vbscript:x", false),
    ] {
        let page = read(&format!("[x]({to})\n"));
        assert_eq!(
            page["blocks"][0]["runs"][0].get("a").is_some(),
            kept,
            "{to}"
        );
    }
}

#[test]
fn lists_nest_and_tick_boxes_have_a_place() {
    let source = format!("{MARKER}\n- [x] one **two**\n- [ ] three\n  1. deep\n  2. deeper\n\n- [ ] loose\n\n  second\n");
    let page = read(&source);
    let list = &page["blocks"][0];
    assert_eq!(
        (&list["kind"], &list["start"]),
        (&json!("list"), &Value::Null)
    );
    let items = list["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    for (item, done, text) in [
        (0, true, "one two"),
        (1, false, "three"),
        (2, false, "loose"),
    ] {
        let task = &items[item]["task"];
        assert_eq!(task["done"], done);
        assert_eq!(at(&source, task), if done { "[x]" } else { "[ ]" });
        assert_eq!(plain(&items[item]["blocks"][0]["runs"]), text);
    }
    let inner = &items[1]["blocks"][1];
    assert_eq!(
        (&inner["kind"], &inner["start"]),
        (&json!("list"), &json!(1))
    );
    assert_eq!(plain(&inner["items"][1]["blocks"][0]["runs"]), "deeper");
    assert_eq!(plain(&items[2]["blocks"][1]["runs"]), "second");
}

#[test]
fn components_and_tables_are_typed() {
    let source = format!("{MARKER}\n```gmd:callout tip\nKeep a copy.\n```\n\n```gmd:chart bar\ntitle: Costs\nPaint | 140\nFloor | 890\n```\n\n```gmd:calc\nlet a = 2\nshow a * 3\n```\n\n| A | B |\n|:-|-:|\n| **x** | 1 |\n\n```gmd:table\ntitle: T\nA | B\n1 | 2\n```\n\n```rust ignore\nfn main() {{}}\n```\n\n---\n\n> quoted\n");
    let page = read(&source);
    let kinds: Vec<_> = page["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "tip",
            "chart",
            "calculation",
            "table",
            "data",
            "code",
            "rule",
            "quote"
        ]
    );
    assert_eq!(page["blocks"][0]["text"], "Keep a copy.\n");
    assert_eq!(
        page["blocks"][1]["bars"][1],
        json!({"label":"Floor","value":890})
    );
    assert_eq!(page["blocks"][2]["values"], json!(["6"]));
    assert_eq!(page["blocks"][3]["align"], json!(["left", "right"]));
    assert_eq!(page["blocks"][3]["rows"][0][0], json!([{"t":"x","b":true}]));
    assert_eq!(page["blocks"][5]["language"], "rust");
    assert_eq!(plain(&page["blocks"][7]["blocks"][0]["runs"]), "quoted");
    assert!(at(&source, &page["blocks"][1]).starts_with("```gmd:chart bar\n"));
}

#[test]
fn errors_name_the_line_and_never_a_part_of_a_page() {
    let page = read(&format!(
        "{MARKER}\n# T\n\n```gmd:chart bar\ntitle: x\nPaint | many\n```\n"
    ));
    assert_eq!(page["line"], 4);
    assert!(page.get("blocks").is_none() && page["error"].as_str().unwrap().contains("line 4"));
    assert_eq!(read("<!-- goreemark:9.9 -->\n")["line"], Value::Null);
    assert!(
        read(&"> ".repeat(200)).get("blocks").is_some()
            || read(&"> ".repeat(200)).get("error").is_some()
    );
    assert!(read(&format!("{}x\n", "> ".repeat(60)))["error"].is_string());
}

#[test]
fn markdown_can_be_read_with_tables_and_ticks() {
    let source = "| A |\n|-|\n| 1 |\n\n- [x] ~~done~~\n\n```gmd:chart bar\nnot read\n```\n";
    let kinds = |extended| -> Vec<String> {
        let page: Value = serde_json::from_str(&page::answer(source.as_bytes(), extended)).unwrap();
        assert_eq!(page["goreemark"], false);
        page["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["kind"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(kinds(false), ["text", "list", "code"]);
    assert_eq!(kinds(true), ["table", "list", "code"]);
    // The ordinary reading stays as it was.
    assert!(!Document::parse(source.as_bytes())
        .unwrap()
        .render_html()
        .unwrap()
        .contains("<table"));
    let html: Value =
        serde_json::from_str(&page::answer(b"<b>x</b> y\n\n<div>\nz\n</div>\n", true)).unwrap();
    assert_eq!(html["blocks"][1]["kind"], "html");
}

#[test]
fn forms_answer_without_a_session() {
    let source = format!("{MARKER}\n```gmd:form\ntitle: Budget\ninput integer guests | Guests | 1 | 20 | 4\ninput checkbox cake | Cake | false\nshow guests * 10\nshow if(cake, \"with cake\", \"no cake\")\n```\n");
    let page = read(&source);
    assert_eq!(page["blocks"][0]["kind"], "form");
    assert_eq!(page["blocks"][0]["state"]["outputs"][0]["value"], "40");
    let ask = |number, entries: &str| -> Value {
        serde_json::from_str(&page::form(source.as_bytes(), number, entries.as_bytes())).unwrap()
    };
    let state = ask(1, r#"[["guests","7"],["cake","true"]]"#);
    assert_eq!(
        (
            &state["ok"],
            &state["outputs"][0]["value"],
            &state["outputs"][1]["value"]
        ),
        (&json!(true), &json!("70"), &json!("with cake"))
    );
    let state = ask(1, r#"[["guests","7"],["guests","99"]]"#);
    assert_eq!(
        (&state["ok"], &state["outputs"][0]["value"]),
        (&json!(false), &json!("70"))
    );
    for (number, entries) in [(0, "[]"), (2, "[]"), (1, "x"), (1, "[[1]]")] {
        assert!(ask(number, entries)["error"].is_string());
    }
}

#[test]
fn every_example_has_a_page_that_covers_its_source_in_order() {
    let mut seen = 0;
    for entry in std::fs::read_dir("examples").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "gmd") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let page = read(&source);
        let mut end = page["body"].as_u64().unwrap();
        for block in page["blocks"]
            .as_array()
            .unwrap_or_else(|| panic!("{path:?}: {page}"))
        {
            assert!(block["at"][0].as_u64().unwrap() >= end, "{path:?}");
            end = block["at"][1].as_u64().unwrap();
        }
        assert!(end as usize <= source.len());
        seen += 1;
    }
    assert!(seen > 3);
}
