use goreemark::{
    metadata::Key,
    structure::{Edit, NodeKind},
    Document, Error, MARKER, MAX_SOURCE,
};
fn check_lossless(s: &str) {
    let d = Document::parse(s.as_bytes()).unwrap();
    let mut cursor = 0;
    let mut result = String::new();
    for r in d.structure().segments() {
        assert_eq!(r.start, cursor);
        assert!(r.end > r.start);
        result.push_str(&s[r.clone()]);
        cursor = r.end;
    }
    assert_eq!(cursor, s.len());
    assert_eq!(result, s);
    for (i, n) in d.structure().nodes().iter().enumerate() {
        assert!(s.get(n.span.clone()).is_some());
        if let Some(parent) = n.parent {
            assert!(parent < i);
            assert!(matches!(
                d.structure().nodes()[parent].kind,
                NodeKind::Container(_)
            ));
        }
    }
}
#[test]
fn lossless_source_partition() {
    for s in [
        "",
        "\n\r\n",
        "## Café\r\n\r\n> **bold** and `x`\r\n",
        "[ref]: /test\n\n[a][ref]\n",
        "  <!-- comment -->\n\n- a\n  - b\n",
        "a &amp; b\\*",
    ] {
        check_lossless(s);
    }
    check_lossless(&format!(
        "{MARKER}\r\n<!-- gmd:meta\r\ntitle: Café\r\n-->\r\n\r\n| a | b |\n|---|---|\n| x | |\n"
    ));
}
#[test]
fn nested_parent_index() {
    let d = Document::parse(b"> **strong**").unwrap();
    let n = d.structure().nodes();
    assert!(n.len() >= 4);
    assert_eq!(n[0].parent, None);
    assert_eq!(n[1].parent, Some(0));
    assert_eq!(n[2].parent, Some(1));
    assert_eq!(n[3].parent, Some(2));
}
#[test]
fn metadata_is_bounded_and_inert() {
    let s=format!("{MARKER}\n<!-- gmd:meta\ntitle: Private <script>\nlanguage: en-US\nauthor: Example\n-->\n# Content");
    let d = Document::parse(s.as_bytes()).unwrap();
    assert_eq!(d.metadata().get(Key::Title), Some("Private <script>"));
    assert_eq!(d.metadata().get(Key::Language), Some("en-US"));
    assert_eq!(d.metadata().keys().count(), 3);
    assert!(!d.render_html().unwrap().contains("Private"));
    assert!(d.render_html().unwrap().contains("<h1>Content</h1>"));
    check_lossless(&s);
}
#[test]
fn metadata_rejections() {
    for body in [
        "title: x\ntitle: y\n-->",
        "unknown: x\n-->",
        "language: en--US\n-->",
        "title: \n-->",
        "title: x -->\n-->",
        "title: x",
        "-->",
        "title: x\ta\n-->",
    ] {
        let s = format!("{MARKER}\n<!-- gmd:meta\n{body}\n");
        assert_eq!(
            Document::parse(s.as_bytes()).unwrap_err(),
            Error::InvalidMetadata,
            "{body}"
        );
    }
    let s = format!("{MARKER}\n<!-- gmd:meta\ntitle: {}\n-->", "x".repeat(1025));
    assert_eq!(
        Document::parse(s.as_bytes()).unwrap_err(),
        Error::InvalidMetadata
    );
}
#[test]
fn metadata_is_opt_in_and_positional() {
    let s = "<!-- gmd:meta\ntitle: x\n-->\n";
    assert_eq!(
        Document::parse(s.as_bytes())
            .unwrap()
            .metadata()
            .keys()
            .count(),
        0
    );
    let s = format!("{MARKER}\n\n{s}");
    assert_eq!(
        Document::parse(s.as_bytes())
            .unwrap()
            .metadata()
            .keys()
            .count(),
        0
    );
}
#[test]
fn guarded_edit_preserves_every_other_byte() {
    let s = format!(
        "{MARKER}\r\n<!-- gmd:meta\r\ntitle: Café\r\n-->\r\n# Old\r\n\r\n<!-- note -->\r\n"
    );
    let d = Document::parse(s.as_bytes()).unwrap();
    let start = s.find("Old").unwrap();
    let changed = d
        .edited(&[Edit {
            span: start..start + 3,
            expected: "Old",
            replacement: "New",
        }])
        .unwrap();
    assert_eq!(changed, s.replace("# Old", "# New"));
    assert_eq!(d.source(), s);
    check_lossless(&changed);
}
#[test]
fn edits_reject_stale_overlap_unicode_header_and_overflow() {
    let s = format!("{MARKER}\nCafé and text");
    let d = Document::parse(s.as_bytes()).unwrap();
    let start = s.find("Café").unwrap();
    for edits in [
        vec![Edit {
            span: start..start + 5,
            expected: "stale",
            replacement: "new",
        }],
        vec![Edit {
            span: start + 4..start + 5,
            expected: "",
            replacement: "x",
        }],
        vec![Edit {
            span: 0..MARKER.len(),
            expected: MARKER,
            replacement: "x",
        }],
        vec![
            Edit {
                span: start..start + 5,
                expected: "Café",
                replacement: "x",
            },
            Edit {
                span: start + 1..start + 2,
                expected: "a",
                replacement: "y",
            },
        ],
        vec![
            Edit {
                span: start..start,
                expected: "",
                replacement: "x",
            },
            Edit {
                span: start..start,
                expected: "",
                replacement: "y",
            },
        ],
    ] {
        assert_eq!(d.edited(&edits).unwrap_err(), Error::InvalidEdit);
    }
    let big = "x".repeat(MAX_SOURCE);
    assert_eq!(
        d.edited(&[Edit {
            span: start..start,
            expected: "",
            replacement: &big
        }])
        .unwrap_err(),
        Error::SourceLimit
    );
}
#[test]
fn edited_candidate_revalidated() {
    let d = Document::parse(b"plain").unwrap();
    assert_eq!(
        d.edited(&[Edit {
            span: 0..0,
            expected: "",
            replacement: "<!-- goreemark:0.1 -->\n"
        }])
        .unwrap_err(),
        Error::InvalidEdit
    );
    assert_eq!(
        d.edited(&[Edit {
            span: 0..0,
            expected: "",
            replacement: "\0"
        }])
        .unwrap_err(),
        Error::InvalidControl
    );
}
#[test]
fn deterministic_mixed_input_regression() {
    let samples = [
        "a",
        "é",
        "**",
        "\r\n",
        "\n",
        "- ",
        "# ",
        "&amp;",
        "`",
        "[",
        "]",
        "> ",
        "<!-- x -->",
        "|",
        "\\",
        "~",
    ];
    let mut state = 0x879ab12du32;
    for _ in 0..500 {
        let mut s = String::new();
        for _ in 0..64 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(samples[state as usize % samples.len()]);
        }
        check_lossless(&s);
    }
}

#[test]
fn multiple_guarded_edits_and_preserved_trivia() {
    let s = "first  \r\nsecond\n\n[unused]: /target\n";
    let d = Document::parse(s.as_bytes()).unwrap();
    let a = s.find("first").unwrap();
    let b = s.find("second").unwrap();
    let edited = d
        .edited(&[
            Edit {
                span: a..a + 5,
                expected: "first",
                replacement: "one",
            },
            Edit {
                span: b..b + 6,
                expected: "second",
                replacement: "two",
            },
        ])
        .unwrap();
    assert_eq!(edited, "one  \r\ntwo\n\n[unused]: /target\n");
    check_lossless(&edited);
}

#[test]
fn metadata_header_cannot_be_injected_through_body_edit() {
    let s = format!("{MARKER}\n# Hello");
    let d = Document::parse(s.as_bytes()).unwrap();
    let offset = s.find("# Hello").unwrap();
    assert_eq!(
        d.edited(&[Edit {
            span: offset..offset,
            expected: "",
            replacement: "<!-- gmd:meta\ntitle: injected\n-->\n"
        }])
        .unwrap_err(),
        Error::InvalidEdit
    );
}
