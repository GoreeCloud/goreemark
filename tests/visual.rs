use goreemark::{
    visual::{Visual, VisualError, MAX_VISUALS},
    Component, Document, Error, MARKER,
};
fn source(kind: &str, body: &str) -> String {
    format!("{MARKER}\n\n```gmd:{kind}\n{body}\n```\n")
}
fn parse(s: &str) -> Document<'_> {
    Document::parse(s.as_bytes()).unwrap()
}
fn invalid(kind: &str, body: &str, expected: VisualError) {
    let s = source(kind, body);
    assert_eq!(
        Document::parse(s.as_bytes()).unwrap_err(),
        Error::InvalidVisual {
            line: 3,
            reason: expected
        }
    );
}
#[test]
fn table_typed_and_escaped() {
    let s = source(
        "table",
        "title: Café & data\nItem | Status\n<script> | Ready\nBook | **literal**",
    );
    let d = parse(&s);
    assert_eq!(d.visuals().len(), 1);
    assert_eq!(d.components()[0].kind, Component::DataTable);
    assert_eq!(d.visuals()[0].span, d.components()[0].span);
    let Visual::Table {
        title,
        headers,
        rows,
    } = &d.visuals()[0].value
    else {
        panic!()
    };
    assert_eq!(title, "Café & data");
    assert_eq!(headers, &["Item", "Status"]);
    assert_eq!(rows[0], ["<script>", "Ready"]);
    let h = d.render_html().unwrap();
    assert!(h.contains("<caption>Café &amp; data</caption>"));
    assert!(h.contains("<th scope=\"col\">Item</th>"));
    assert!(h.contains("<td>&lt;script&gt;</td>"));
    assert!(h.contains("<td>**literal**</td>"));
    assert!(!h.contains("<script>"));
    assert_eq!(d.source(), s);
}
#[test]
fn bar_chart_preserves_exact_values_and_zero_scale() {
    let s = source(
        "chart bar",
        "title: Hours\nMonday | 2\nTuesday | 5\nWednesday | 0",
    );
    let d = parse(&s);
    let Visual::BarChart { bars, .. } = &d.visuals()[0].value else {
        panic!()
    };
    assert_eq!(bars[1].value, 5);
    let h = d.render_html().unwrap();
    assert!(h.contains("<th scope=\"row\">Tuesday</th><td>5</td>"));
    assert!(h.contains("<meter min=\"0\" max=\"5\" value=\"2\" aria-hidden=\"true\">"));
    let s = source("chart bar", "title: Zero\nA | 0");
    assert!(parse(&s)
        .render_html()
        .unwrap()
        .contains("max=\"1\" value=\"0\""));
}
#[test]
fn progress_has_native_label_and_visible_value() {
    let s = source("progress", "label: Reading\nvalue: 3\nmax: 5");
    let d = parse(&s);
    assert_eq!(
        d.visuals()[0].value,
        Visual::Progress {
            label: "Reading".into(),
            value: 3,
            max: 5
        }
    );
    let h = d.render_html().unwrap();
    assert!(h.contains("<label>Reading <progress value=\"3\" max=\"5\"></progress></label> 3 / 5"));
}
#[test]
fn quiz_self_check_has_native_disclosure() {
    let s=source("quiz","question: 2 + 2?\nchoice: 3\nchoice: 4\nchoice: 5\nanswer: 2\nexplanation: Two plus two is four.");
    let d = parse(&s);
    let Visual::Quiz {
        choices, answer, ..
    } = &d.visuals()[0].value
    else {
        panic!()
    };
    assert_eq!(*answer, 1);
    assert_eq!(choices[*answer], "4");
    let h = d.render_html().unwrap();
    assert!(h.contains("<ol><li>3</li><li>4</li><li>5</li></ol>"));
    assert!(h.contains("<details><summary>Reveal answer</summary><p>2: 4</p>"));
    assert!(h.contains("Two plus two is four."));
    assert!(!h.contains("<form"));
}
#[test]
fn strict_schemas_and_numeric_ranges() {
    use VisualError::*;
    for b in [
        "title: X\nA | B\nx",
        "title: X\nA | B\nx | y | z",
        "title: X\nA",
        "title: X\nA | B\nx|y",
        "title: X\nA | B\nx | ",
        "title: X\nA\n\nx",
    ] {
        invalid("table", b, Syntax);
    }
    invalid("table", "title: X\nA | A\nx | y", Duplicate);
    invalid("chart bar", "title: X\nA | 1\nA | 2", Duplicate);
    for b in [
        "title: X\nA | -1",
        "title: X\nA | 1.2",
        "title: X\nA | 1 onload=x",
    ] {
        invalid("chart bar", b, Syntax);
    }
    invalid("chart bar", "title: X\nA | 1000000001", Range);
    invalid("progress", "label: X\nvalue: 2\nmax: 1", Range);
    invalid("progress", "label: X\nvalue: 0\nmax: 0", Range);
    invalid("progress", "label: X\nvalue: 1\nmax: 2\nextra: x", Syntax);
    invalid(
        "quiz",
        "question: X\nchoice: A\nchoice: B\nanswer: 0",
        Range,
    );
    invalid(
        "quiz",
        "question: X\nchoice: A\nchoice: B\nanswer: 3",
        Range,
    );
    invalid(
        "quiz",
        "question: X\nchoice: A\nchoice: A\nanswer: 1",
        Duplicate,
    );
    invalid("quiz", "question: X\nchoice: A\nanswer: 1", Syntax);
    invalid("quiz", "question: X\nchoice: A\nchoice: B", Syntax);
}
#[test]
fn payload_and_collection_limits() {
    use VisualError::Limit;
    invalid("table", &format!("title: {}\nA\nx", "x".repeat(257)), Limit);
    invalid(
        "table",
        &format!("title: X\nA\n{}", "x\n".repeat(65).trim_end()),
        Limit,
    );
    invalid(
        "table",
        &format!("title: X\n{}\nx", "a | ".repeat(12) + "b"),
        Limit,
    );
    let bars = (0..33)
        .map(|i| format!("B{i} | 1"))
        .collect::<Vec<_>>()
        .join("\n");
    invalid("chart bar", &format!("title: X\n{bars}"), Limit);
    let choices = (0..9)
        .map(|i| format!("choice: {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    invalid("quiz", &format!("question: X\n{choices}\nanswer: 1"), Limit);
    invalid(
        "table",
        &format!("title: X\nA\n{}", "x".repeat(8193)),
        Limit,
    );
    let s = format!(
        "{MARKER}\n{}",
        "```gmd:progress\nlabel: X\nvalue: 0\nmax: 1\n```\n\n".repeat(MAX_VISUALS + 1)
    );
    assert!(matches!(
        Document::parse(s.as_bytes()),
        Err(Error::InvalidVisual { reason: Limit, .. })
    ));
}
#[test]
fn profile_and_literal_fences_do_not_activate() {
    let plain = "```gmd:progress\ninvalid\n```";
    assert!(parse(plain).visuals().is_empty());
    let s = format!("{MARKER}\n````text\n{plain}\n````");
    assert!(parse(&s).visuals().is_empty());
}
#[test]
fn mixed_component_order_and_nested_fences() {
    let s=format!("{MARKER}\n\n```gmd:calc\nshow 7\n```\n\n> ```gmd:progress\n> label: Nested\n> value: 0\n> max: 2\n> ```\n\n```gmd:details\nPlain\n```\n\n```gmd:chart bar\ntitle: End\nA | 1\n```");
    let d = parse(&s);
    assert_eq!(d.visuals().len(), 2);
    assert_eq!(d.calculations().len(), 1);
    assert_eq!(
        d.structure()
            .segments()
            .iter()
            .map(|r| &s[r.clone()])
            .collect::<String>(),
        s
    );
    let h = d.render_html().unwrap();
    let ordered = ["<pre>7</pre>", "<label>Nested", "Plain", "<caption>End"];
    assert!(ordered
        .windows(2)
        .all(|w| h.find(w[0]).unwrap() < h.find(w[1]).unwrap()));
}
#[test]
fn guarded_edits_revalidate_visuals() {
    use goreemark::structure::Edit;
    let s = source("progress", "label: X\nvalue: 1\nmax: 2");
    let d = parse(&s);
    let i = s.find("max: 2").unwrap() + 5;
    assert!(matches!(
        d.edited(&[Edit {
            span: i..i + 1,
            expected: "2",
            replacement: "0"
        }]),
        Err(Error::InvalidVisual {
            reason: VisualError::Range,
            ..
        })
    ));
    let changed = d
        .edited(&[Edit {
            span: i..i + 1,
            expected: "2",
            replacement: "3",
        }])
        .unwrap();
    assert!(parse(&changed).render_html().unwrap().contains("max=\"3\""));
    assert_eq!(d.source(), s);
}
#[test]
fn hostile_author_strings_never_become_markup() {
    let s=source("quiz","question: </strong><img src=x onerror=alert(1)>\nchoice: <svg/onload=x>\nchoice: &lt;script&gt;\nanswer: 1\nexplanation: </details><iframe src=x>");
    let h = parse(&s).render_html().unwrap();
    for bad in ["<img", "<svg", "<iframe", "<script"] {
        assert!(!h.contains(bad));
    }
    assert!(h.contains("&lt;img"));
    assert!(h.contains("&amp;lt;script&amp;gt;"));
}
#[test]
fn generated_chart_values_match_model_and_render() {
    let mut state = 0x342ba1u32;
    for _ in 0..500 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = state % 100000;
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let b = state % 100000;
        let s = source("chart bar", &format!("title: Values\nA | {a}\nB | {b}"));
        let h = parse(&s).render_html().unwrap();
        assert!(h.contains(&format!("max=\"{}\" value=\"{a}\"", a.max(b).max(1))));
        assert!(h.contains(&format!("max=\"{}\" value=\"{b}\"", a.max(b).max(1))));
    }
}
