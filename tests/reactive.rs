use goreemark::{
    expression::{CalcError, Value},
    package::{pack, Package},
    reactive::{Form, FormError, InputKind},
    visual::Visual,
    Document, MARKER,
};
fn source(payload: &str) -> String {
    format!("{MARKER}\n\n```gmd:form\n{payload}\n```\n")
}
const FORM:&str="title: Budget\ninput integer price | Unit cents | 0 | 100000 | 2500\ninput slider qty | Quantity | 1 | 10 | 1 | 4\ninput checkbox discount | Discount | false\ninput choice plan | Plan | basic | basic | plus\ninput text note | Note | 40 | Sample\nlet total = price * qty\nshow if(discount, total - 500, total)\nshow if(plan == \"plus\", \"Premium\", \"Basic\")\nshow note";
fn form<'a>(doc: &'a Document<'_>) -> &'a Form {
    let Visual::Form(form) = &doc.visuals()[0].value else {
        panic!()
    };
    form
}
#[test]
fn defaults_and_typed_updates() {
    let s = source(FORM);
    let d = Document::parse(s.as_bytes()).unwrap();
    let f = form(&d);
    assert_eq!(f.inputs().len(), 5);
    assert!(matches!(f.inputs()[1].kind, InputKind::Slider { .. }));
    assert_eq!(
        f.defaults(),
        &[
            Value::Integer(10000),
            Value::Text("Basic".into()),
            Value::Text("Sample".into())
        ]
    );
    let mut session = f.session();
    let result = session
        .apply_text(&[
            ("qty", "6"),
            ("discount", "true"),
            ("plan", "plus"),
            ("note", "Café"),
        ])
        .unwrap();
    assert_eq!(
        result.outputs,
        [
            Value::Integer(14500),
            Value::Text("Premium".into()),
            Value::Text("Café".into())
        ]
    );
    session.apply_text(&[("price", "1000")]).unwrap();
    assert_eq!(session.snapshot().outputs[0], Value::Integer(5500));
    assert_eq!(f.session().snapshot().outputs[0], Value::Integer(10000));
    session.reset();
    assert_eq!(session.snapshot().outputs, f.defaults());
}
#[test]
fn rejected_batch_is_atomic() {
    let s = source(FORM);
    let d = Document::parse(s.as_bytes()).unwrap();
    let mut x = form(&d).session();
    let before = x.snapshot().clone();
    for updates in [
        vec![("qty", "2"), ("plan", "unknown")],
        vec![("qty", "2"), ("qty", "3")],
        vec![("qty", "0")],
        vec![("discount", "1")],
        vec![("missing", "x")],
        vec![("note", "\u{1b}")],
    ] {
        assert!(x.apply_text(&updates).is_err());
        assert_eq!(x.snapshot(), &before);
    }
    assert_eq!(
        x.apply(&[("qty", Value::Boolean(true))]),
        Err(FormError::Type)
    );
    assert_eq!(x.snapshot(), &before);
}
#[test]
fn calculation_failure_rolls_back() {
    let s = source("title: Division\ninput integer x | Denominator | 0 | 10 | 2\nshow 100 / x");
    let d = Document::parse(s.as_bytes()).unwrap();
    let mut session = form(&d).session();
    let before = session.snapshot().clone();
    assert_eq!(
        session.apply_text(&[("x", "0")]),
        Err(FormError::Calculation(CalcError::Arithmetic))
    );
    assert_eq!(session.snapshot(), &before);
    assert_eq!(
        session.apply_text(&[("x", "4")]).unwrap().outputs,
        [Value::Integer(25)]
    );
}
#[test]
fn hostile_text_is_data_and_static_html_escaped() {
    let s = source("title: <script>\ninput text note | Note | 80 | <img src=x>\nshow note");
    let d = Document::parse(s.as_bytes()).unwrap();
    let h = d.render_html().unwrap();
    assert!(h.contains("&lt;img src=x&gt;"));
    assert!(!h.contains("<img"));
    assert!(!h.contains("<script>"));
    assert!(!h.contains("<form"));
    assert!(!h.contains("<input"));
    let mut x = form(&d).session();
    let value = "\"\nshow 1/0";
    assert!(x.apply_text(&[("note", value)]).is_err());
    let value = "if(true, 1, 1/0)";
    assert_eq!(
        x.apply_text(&[("note", value)]).unwrap().outputs,
        [Value::Text(value.into())]
    );
}
#[test]
fn invalid_grammar_and_defaults() {
    for payload in [
        "title: X\ninput slider x | X | 0 | 10 | 3 | 0\nshow x",
        "title: X\ninput integer x | X | 0 | 2 | 3\nshow x",
        "title: X\ninput choice x | X | c | a | b\nshow x",
        "title: X\ninput choice x | X | a | a | a\nshow x",
        "title: X\ninput text x | X | 2 | café\nshow x",
        "title: X\ninput checkbox true | X | true\nshow true",
        "title: X\ninput checkbox x | X | false\nlet x = true\nshow x",
        "title: X\ninput checkbox x | X | false\nshow missing",
        "title: X\ninput checkbox x | X | false\nshow env(\"HOME\")",
        "title: X\ninput checkbox x | X | false\nshow 1 / 0",
        "title: X\ninput checkbox x | X | false",
        "title: X\ninput checkbox x | X | false\nshow x\ninput checkbox y | Y | false",
        "title: X\ninput checkbox x | X | false\ninput checkbox x | X | false\nshow x",
    ] {
        assert!(
            Document::parse(source(payload).as_bytes()).is_err(),
            "{payload}"
        );
    }
}
#[test]
fn limits_and_slider_step() {
    let s = source("title: X\ninput slider x | X | -10 | 10 | 5 | 0\nshow x");
    let d = Document::parse(s.as_bytes()).unwrap();
    let mut x = form(&d).session();
    assert!(x.apply_text(&[("x", "1")]).is_err());
    assert_eq!(
        x.apply_text(&[("x", "-5")]).unwrap().outputs,
        [Value::Integer(-5)]
    );
    let many = (0..17)
        .map(|i| format!("input checkbox x{i} | X | false\n"))
        .collect::<String>();
    assert!(Document::parse(source(&format!("title: X\n{many}show x0")).as_bytes()).is_err());
    let s = format!(
        "{MARKER}\n{}",
        "```gmd:form\ntitle: X\ninput checkbox x | X | false\nshow x\n```\n\n".repeat(9)
    );
    assert!(Document::parse(s.as_bytes()).is_err());
}
#[test]
fn package_source_and_guarded_edits() {
    use goreemark::structure::Edit;
    let s = source(FORM);
    let d = Document::parse(s.as_bytes()).unwrap();
    let i = s.find("2500").unwrap();
    assert!(d
        .edited(&[Edit {
            span: i..i + 4,
            expected: "2500",
            replacement: "-1"
        }])
        .is_err());
    let z = pack(s.as_bytes(), &[]).unwrap();
    let p = Package::open(&z).unwrap();
    assert_eq!(p.document(), s.as_bytes());
    assert_eq!(p.render_html().unwrap(), d.render_html().unwrap());
    let body = s.split_once('\n').unwrap().1;
    assert!(Document::parse(body.as_bytes())
        .unwrap()
        .visuals()
        .is_empty());
}
#[test]
fn generated_recalculations_match_integer_model() {
    let s = source(FORM);
    let d = Document::parse(s.as_bytes()).unwrap();
    let mut x = form(&d).session();
    let mut state = 0x1248acefu32;
    for _ in 0..500 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let p = (state % 100001) as i64;
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let q = (state % 10 + 1) as i64;
        let discount = state & 256 != 0;
        assert_eq!(
            x.apply(&[
                ("price", Value::Integer(p)),
                ("qty", Value::Integer(q)),
                ("discount", Value::Boolean(discount))
            ])
            .unwrap()
            .outputs[0],
            Value::Integer(p * q - if discount { 500 } else { 0 })
        );
    }
}

#[test]
fn constructed_invalid_slider_cannot_panic() {
    use goreemark::reactive::Input;
    for kind in [
        InputKind::Slider {
            min: 0,
            max: 10,
            step: 0,
        },
        InputKind::Slider {
            min: i64::MIN,
            max: i64::MAX,
            step: 1,
        },
    ] {
        let input = Input {
            name: "x".into(),
            label: "X".into(),
            kind,
            default: Value::Integer(0),
        };
        assert!(input.parse_value("1").is_err());
    }
}
