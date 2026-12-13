use goreemark::{
    expression::{evaluate, CalcError, Value, MAX_CALCULATIONS, MAX_PROGRAM},
    Document, Error, MARKER,
};
use Value::{Boolean, Integer, Text};
fn val(s: &str) -> Value {
    evaluate(&format!("show {s}")).unwrap().remove(0)
}
#[test]
fn precedence_and_signed_arithmetic() {
    assert_eq!(val("2 + 3 * 4"), Integer(14));
    assert_eq!(val("(2 + 3) * 4"), Integer(20));
    assert_eq!(val("10 - 3 - 2"), Integer(5));
    assert_eq!(val("-7 / 3"), Integer(-2));
    assert_eq!(val("-7 % 3"), Integer(-1));
    assert_eq!(val("-(-2)"), Integer(2));
}
#[test]
fn typed_variables_and_conditional_values() {
    assert_eq!(evaluate("let price = 25\nlet quantity = 4\nlet total = price * quantity\nshow total\nshow if(total >= 100, \"Budget reached\", \"Within budget\")").unwrap(),vec![Integer(100),Text("Budget reached".into())]);
    assert_eq!(val("!(2 > 3) && 4 != 5 || false"), Boolean(true));
    assert_eq!(val("if(false, 10, 20)"), Integer(20));
    assert_eq!(val("\"Café\" == \"Café\""), Boolean(true));
    assert_eq!(val(r#""a\"b\\c""#), Text("a\"b\\c".into()));
}
#[test]
fn arithmetic_denials() {
    for s in [
        "9223372036854775807 + 1",
        "1 / 0",
        "1 % 0",
        "9223372036854775807 * 2",
        "-(-9223372036854775807 - 1)",
        "(-9223372036854775807 - 1) / -1",
        "9223372036854775808",
    ] {
        assert_eq!(
            evaluate(&format!("show {s}")),
            Err(CalcError::Arithmetic),
            "{s}"
        );
    }
}
#[test]
fn type_denials_and_eager_evaluation() {
    for s in [
        "true + 1",
        "1 == false",
        "1 && true",
        "!1",
        "-\"x\"",
        "if(1, 2, 3)",
        "if(true, 1, \"x\")",
        "\"a\" < \"b\"",
    ] {
        assert_eq!(evaluate(&format!("show {s}")), Err(CalcError::Type), "{s}");
    }
    assert_eq!(
        evaluate("show if(true, 1, 1/0)"),
        Err(CalcError::Arithmetic)
    );
    assert_eq!(
        evaluate("show false && (1/0 == 0)"),
        Err(CalcError::Arithmetic)
    );
}
#[test]
fn no_external_calls_or_forward_references() {
    for s in [
        "show read(\"/etc/passwd\")",
        "show env(\"HOME\")",
        "show system(\"echo x\")",
        "show x\nlet x = 1",
        "let x = x\nshow x",
        "show true.field",
        "show [1]",
        "show 1; show 2",
        "show `id`",
        "show 1.5",
        "show \"\\n\"",
    ] {
        assert!(evaluate(s).is_err(), "{s}");
    }
    assert_eq!(
        evaluate("let x = 1\nlet x = 2\nshow x"),
        Err(CalcError::DuplicateVariable)
    );
    assert_eq!(evaluate("let true = 1\nshow true"), Err(CalcError::Syntax));
    assert_eq!(evaluate("let x = 1"), Err(CalcError::MissingOutput));
}
#[test]
fn resource_limits() {
    assert_eq!(
        evaluate(&" ".repeat(MAX_PROGRAM + 1)),
        Err(CalcError::Limit)
    );
    assert_eq!(
        evaluate(&format!("show {}1{}", "(".repeat(33), ")".repeat(33))),
        Err(CalcError::Limit)
    );
    assert_eq!(
        evaluate(&format!("show {}1", "1+".repeat(130))),
        Err(CalcError::Limit)
    );
    assert_eq!(evaluate(&"show 1\n".repeat(65)), Err(CalcError::Limit));
    assert_eq!(
        evaluate(&format!("show \"{}\"", "x".repeat(1025))),
        Err(CalcError::Limit)
    );
    let s = format!("let x = \"{}\"\n{}", "x".repeat(1024), "show x\n".repeat(8));
    assert_eq!(evaluate(&s), Err(CalcError::Limit));
}
#[test]
fn document_rendering_and_roundtrip() {
    let s=format!("{MARKER}\r\n\r\n```gmd:calc\r\nlet price = 25\r\nshow price * 4\r\nshow if(true, \"<script>alert(1)</script>\", \"no\")\r\n```\r\n");
    let d = Document::parse(s.as_bytes()).unwrap();
    assert_eq!(d.source(), s);
    assert_eq!(d.calculations().len(), 1);
    assert_eq!(d.calculations()[0].values[0], Integer(100));
    let h = d.render_html().unwrap();
    assert!(h.contains("100\n&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!h.contains("<script>"));
    assert!(!h.contains("let price"));
    assert!(h.contains("</pre></section>"));
}
#[test]
fn fenced_opt_in_and_scope_isolation() {
    let ordinary = "```gmd:calc\nshow 2+3\n```";
    let d = Document::parse(ordinary.as_bytes()).unwrap();
    assert!(d.calculations().is_empty());
    assert!(d.render_html().unwrap().contains("show 2+3"));
    let s = format!("{MARKER}\n```gmd:calc\nlet x = 1\nshow x\n```\n\n```gmd:calc\nshow x\n```");
    assert!(matches!(
        Document::parse(s.as_bytes()),
        Err(Error::InvalidCalculation {
            reason: CalcError::UnknownVariable,
            ..
        })
    ));
}
#[test]
fn document_denial_and_block_budget() {
    let s = format!("{MARKER}\n\n```gmd:calc\nshow 1/0\n```");
    assert_eq!(
        Document::parse(s.as_bytes()).unwrap_err(),
        Error::InvalidCalculation {
            line: 3,
            reason: CalcError::Arithmetic
        }
    );
    let s = format!(
        "{MARKER}\n{}",
        "```gmd:calc\nshow 1\n```\n\n".repeat(MAX_CALCULATIONS + 1)
    );
    assert!(matches!(
        Document::parse(s.as_bytes()),
        Err(Error::InvalidCalculation {
            reason: CalcError::Limit,
            ..
        })
    ));
}
#[test]
fn generated_arithmetic_crosscheck() {
    let mut state = 0x1248acefu32;
    for _ in 0..1000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = (state % 2001) as i64 - 1000;
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let b = (state % 2001) as i64 - 1000;
        assert_eq!(val(&format!("({a}) * ({b}) + 7")), Integer(a * b + 7));
    }
}

#[test]
fn multiple_blocks_render_in_document_order() {
    let s=format!("{MARKER}\n\n```gmd:calc\nlet x = 2\nshow x\n```\n\n```gmd:details\nplain details\n```\n\n> ```gmd:calc\n> let x = 9\n> show x\n> ```\n");
    let d = Document::parse(s.as_bytes()).unwrap();
    assert_eq!(d.calculations().len(), 2);
    assert_eq!(d.calculations()[0].values, vec![Integer(2)]);
    assert_eq!(d.calculations()[1].values, vec![Integer(9)]);
    assert!(d.calculations()[0].span.end <= d.calculations()[1].span.start);
    let h = d.render_html().unwrap();
    assert!(h.find("<pre>2</pre>").unwrap() < h.find("<pre>9</pre>").unwrap());
    assert!(h.contains("plain details"));
    assert_eq!(h.matches("<section>").count(), 2);
    assert_eq!(h.matches("</section>").count(), 2);
}
#[test]
fn guarded_edit_rejects_invalid_calculation() {
    use goreemark::structure::Edit;
    let s = format!("{MARKER}\n```gmd:calc\nshow 12 / 3\n```");
    let d = Document::parse(s.as_bytes()).unwrap();
    let i = s.find("12 / 3").unwrap();
    assert!(matches!(
        d.edited(&[Edit {
            span: i..i + 6,
            expected: "12 / 3",
            replacement: "12 / 0"
        }]),
        Err(Error::InvalidCalculation {
            reason: CalcError::Arithmetic,
            ..
        })
    ));
    let out = d
        .edited(&[Edit {
            span: i..i + 6,
            expected: "12 / 3",
            replacement: "12 / 2",
        }])
        .unwrap();
    assert_eq!(
        Document::parse(out.as_bytes()).unwrap().calculations()[0].values,
        vec![Integer(6)]
    );
    assert_eq!(d.source(), s);
}
#[test]
fn ordinary_code_fence_and_metadata_never_execute() {
    let s=format!("{MARKER}\n<!-- gmd:meta\ntitle: show 1/0\n-->\n\n````text\n```gmd:calc\nshow 1/0\n```\n````");
    let d = Document::parse(s.as_bytes()).unwrap();
    assert!(d.calculations().is_empty());
    assert!(d.render_html().unwrap().contains("show 1/0"));
}
#[test]
fn large_generated_malformed_expressions_do_not_panic() {
    let alphabet = [
        "(", ")", "1", "0", "+", "*", "/", "true", "false", "\"", "é", "<", "&", " ", ",", "if",
        "x",
    ];
    let mut state = 0x2a1d983bu32;
    for _ in 0..1000 {
        let mut text = String::from("show ");
        for _ in 0..48 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            text.push_str(alphabet[state as usize % alphabet.len()]);
        }
        let _ = evaluate(&text);
    }
}
