use goreemark::{Component, Document, Error, Profile, MARKER, MAX_SOURCE};
fn render(s: &str) -> String {
    Document::parse(s.as_bytes())
        .unwrap()
        .render_html()
        .unwrap()
}
#[test]
fn markdown_keeps_double_underscore_bold() {
    let d = Document::parse(b"# Title\n\n__bold__").unwrap();
    assert_eq!(d.profile(), Profile::Markdown);
    assert!(d.render_html().unwrap().contains("<strong>bold</strong>"));
}
#[test]
fn source_preserved_with_crlf_unicode() {
    let s = format!("{MARKER}\r\n# Caf\u{e9}\r\n\r\ntext");
    let d = Document::parse(s.as_bytes()).unwrap();
    assert_eq!(d.source(), s);
    assert_eq!(d.profile(), Profile::GoreeMark01);
}
#[test]
fn profile_is_opt_in() {
    let s = "```gmd:callout warning\nhello\n```";
    assert!(Document::parse(s.as_bytes())
        .unwrap()
        .components()
        .is_empty());
    assert!(!render(s).contains("<aside>"));
}
#[test]
fn warning_has_span_and_inert_content() {
    let s = format!("{MARKER}\n\n```gmd:callout warning\n<script>alert(1)</script>\n```\n");
    let d = Document::parse(s.as_bytes()).unwrap();
    assert_eq!(d.components()[0].kind, Component::Warning);
    assert!(d.source()[d.components()[0].span.clone()].starts_with("```"));
    let h = d.render_html().unwrap();
    assert!(h.contains("<aside><p><strong>Warning</strong></p><pre>"));
    assert!(h.contains("&lt;script&gt;"));
    assert!(!h.contains("<script>"));
    assert!(h.contains("</pre></aside>"));
}
#[test]
fn details_native_and_closed() {
    let h = render(&format!("{MARKER}\n```gmd:details\nAnswer\n```\n"));
    assert!(h.contains("<details><summary>Details</summary>"));
    assert!(h.contains("</pre></details>"));
}
#[test]
fn unknown_component_fails_closed() {
    let s = format!("{MARKER}\n```gmd:execute\nrm\n```");
    assert_eq!(
        Document::parse(s.as_bytes()).unwrap_err(),
        Error::InvalidComponent { line: 2 }
    );
}
#[test]
fn attributes_not_executable() {
    let s = format!("{MARKER}\n```gmd:callout note onload=x\nx\n```");
    assert!(matches!(
        Document::parse(s.as_bytes()),
        Err(Error::InvalidComponent { .. })
    ));
}
#[test]
fn bad_version_rejected() {
    assert_eq!(
        Document::parse(b"<!-- goreemark:9 -->\n").unwrap_err(),
        Error::UnsupportedVersion
    );
}
#[test]
fn invalid_utf8_control_and_size() {
    assert_eq!(Document::parse(&[0xff]).unwrap_err(), Error::InvalidUtf8);
    assert_eq!(Document::parse(b"a\0b").unwrap_err(), Error::InvalidControl);
    assert_eq!(
        Document::parse(&vec![b'a'; MAX_SOURCE + 1]).unwrap_err(),
        Error::SourceLimit
    );
}
#[test]
fn raw_html_links_and_images_inert() {
    let h=render("<img src=https://evil.test/p onerror=alert(1)>\n\n[open](javascript:alert%281%29) ![photo](https://evil.test/p)\n\n<a href='https://evil.test'>x</a>");
    assert!(!h.contains("<img"));
    assert!(!h.contains("<a href"));
    assert!(!h.contains("javascript:"));
    assert!(h.contains("[Image: photo]"));
    assert!(h.contains("default-src 'none'"));
    assert!(h.contains("&lt;img"));
}
#[test]
fn gfm_subset() {
    let h = render(&format!(
        "{MARKER}\n\n| A | B |\n|---|---|\n|1|2|\n\n~~old~~\n\n- [x] done\n"
    ));
    assert!(h.contains("<table>"));
    assert!(h.contains("<del>old</del>"));
    assert!(h.contains("disabled"));
}
#[test]
fn ordinary_fenced_content_not_activated() {
    let h = render(&format!(
        "{MARKER}\n\n````text\n```gmd:details\nx\n```\n````"
    ));
    assert!(!h.contains("<details>"));
}
#[test]
fn deterministic_output() {
    let s = format!("{MARKER}\n# Hello\n\n**bold**\n");
    assert_eq!(render(&s), render(&s));
}

#[test]
fn hostile_code_info_and_nested_image_labels_remain_inert() {
    let h = render(
        "```x\"onmouseover=\"alert(1)\nhello\n```\n\n[![a](https://bad.test)](https://bad.test)",
    );
    assert!(!h.contains("onmouseover=\""));
    assert!(!h.contains("href="));
    assert!(!h.contains("src="));
    assert!(h.contains("[Image: a]"));
}

#[test]
fn many_components_remain_bounded_and_ordered() {
    let mut s = format!("{MARKER}\n");
    for _ in 0..2000 {
        s.push_str("```gmd:callout note\nx\n```\n\n");
    }
    let doc = Document::parse(s.as_bytes()).unwrap();
    assert_eq!(doc.components().len(), 2000);
    assert!(doc
        .components()
        .windows(2)
        .all(|w| w[0].span.end <= w[1].span.start));
    assert_eq!(doc.render_html().unwrap().matches("<aside>").count(), 2000);
}
