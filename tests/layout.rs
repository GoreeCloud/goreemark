use base64::{engine::general_purpose::STANDARD, Engine};
use goreemark::{
    layout::{Mode, Tracks, STYLESHEET},
    package::{pack, Package},
    visual::{Visual, VisualError},
    Document, Error, MARKER,
};
use sha2::{Digest, Sha256};
fn source(kind: &str, payload: &str) -> String {
    format!("{MARKER}\n\n```gmd:{kind}\n{payload}\n```\n")
}
fn columns() -> String {
    source("columns","title: Study\ncolumns: 2\npanel: Reading\ntext: Read a chapter.\npanel: Practice\ntext: Solve problems.")
}
#[test]
fn typed_columns_and_source() {
    let s = columns();
    let d = Document::parse(s.as_bytes()).unwrap();
    let Visual::Layout(l) = &d.visuals()[0].value else {
        panic!()
    };
    assert_eq!(l.mode, Mode::Columns);
    assert_eq!(l.tracks, Some(Tracks::Two));
    assert_eq!(l.panels[1].paragraphs, ["Solve problems."]);
    assert_eq!(d.source(), s);
    assert_eq!(d.visuals()[0].span, d.components()[0].span);
    assert_eq!(
        d.structure()
            .segments()
            .iter()
            .map(|r| &s[r.clone()])
            .collect::<String>(),
        s
    );
}
#[test]
fn fixed_hash_and_responsive_css() {
    let s = columns();
    let d = Document::parse(s.as_bytes()).unwrap();
    let h = d.render_html().unwrap();
    let css = h
        .split("<style>")
        .nth(1)
        .unwrap()
        .split("</style>")
        .next()
        .unwrap();
    assert_eq!(css, STYLESHEET);
    assert!(h.contains(&format!(
        "style-src 'sha256-{}'",
        STANDARD.encode(Sha256::digest(css.as_bytes()))
    )));
    assert!(!h.contains("unsafe-inline"));
    assert!(!h.contains("img-src data:"));
    assert!(h.contains("class=\"gmd-columns gmd-two\""));
    assert!(css.contains("@media(max-width:600px)"));
    assert!(css.contains("@media print"));
}
#[test]
fn card_section_grid_semantics_and_escaping() {
    let s = format!(
        "{}\n{}\n{}",
        source("card", "title: <script>\ntext: **literal** & <img src=x>"),
        source("section", "title: Overview\ntext: One\ntext: Two")
            .split_once('\n')
            .unwrap()
            .1,
        source(
            "grid",
            "title: Grid\ncolumns: 3\npanel: A\ntext: X\npanel: B\ntext: Y"
        )
        .split_once('\n')
        .unwrap()
        .1
    );
    let h = Document::parse(s.as_bytes())
        .unwrap()
        .render_html()
        .unwrap();
    assert!(h.contains("<section class=\"gmd-card\"><h2>&lt;script&gt;</h2>"));
    assert!(h.contains("**literal** &amp; &lt;img src=x&gt;"));
    assert!(h.contains("<section class=\"gmd-section\"><h2>Overview</h2><p>One</p><p>Two</p>"));
    assert!(h.contains("class=\"gmd-grid gmd-three\""));
    assert_eq!(h.matches("<style>").count(), 1);
    assert!(!h.contains("<script>"));
}
#[test]
fn grammar_rejects_bad_fields_and_incomplete_panels() {
    for body in [
        "title: X\ncolumns: 5\npanel: A\ntext: X",
        "title: X\ncolumns: 2\npanel: A\ntext: X",
        "title: X\ncolumns: 2\npanel: A\npanel: B\ntext: X",
        "title: X\ncolumns: 2\ntext: X\npanel: A\ntext: Y",
        "title: X\ncolumns: 2\npanel: A\ntext: X\npanel: B\ntext: Y\ncss: url(x)",
        "title: X\ncolumns: 2\npanel: A\ntext: X\npanel: B\ntext: ",
    ] {
        assert!(
            matches!(
                Document::parse(source("columns", body).as_bytes()),
                Err(Error::InvalidVisual { .. })
            ),
            "{body}"
        );
    }
    for kind in ["card", "section"] {
        assert!(Document::parse(source(kind, "title: X").as_bytes()).is_err());
    }
}
#[test]
fn bounded_panels_and_paragraphs() {
    let many = format!("title: X\ncolumns: 4\n{}", "panel: X\ntext: Y\n".repeat(13));
    assert!(matches!(
        Document::parse(source("grid", many.trim_end()).as_bytes()),
        Err(Error::InvalidVisual {
            reason: VisualError::Limit,
            ..
        })
    ));
    let many = format!("title: X\n{}", "text: Y\n".repeat(9));
    assert!(matches!(
        Document::parse(source("card", many.trim_end()).as_bytes()),
        Err(Error::InvalidVisual {
            reason: VisualError::Limit,
            ..
        })
    ));
    let long = format!("title: X\ntext: {}", "a".repeat(257));
    assert!(matches!(
        Document::parse(source("card", &long).as_bytes()),
        Err(Error::InvalidVisual {
            reason: VisualError::Limit,
            ..
        })
    ));
}
#[test]
fn ordinary_markdown_and_other_components_unchanged() {
    let s = columns();
    let body = s.split_once('\n').unwrap().1;
    let h = Document::parse(body.as_bytes())
        .unwrap()
        .render_html()
        .unwrap();
    assert!(!h.contains("<style>"));
    assert!(h.contains("language-gmd:columns"));
    let s = source("progress", "label: X\nvalue: 1\nmax: 2");
    assert!(!Document::parse(s.as_bytes())
        .unwrap()
        .render_html()
        .unwrap()
        .contains("style-src"));
}
#[test]
fn guarded_edit_and_package_preserve_layout() {
    use goreemark::structure::Edit;
    let s = columns();
    let d = Document::parse(s.as_bytes()).unwrap();
    let i = s.find("columns: 2").unwrap() + 9;
    assert!(d
        .edited(&[Edit {
            span: i..i + 1,
            expected: "2",
            replacement: "3"
        }])
        .is_err());
    let bytes = pack(s.as_bytes(), &[]).unwrap();
    let p = Package::open(&bytes).unwrap();
    assert_eq!(p.render_html().unwrap(), d.render_html().unwrap());
    assert_eq!(p.document(), s.as_bytes());
}
#[test]
fn mixed_media_and_layout_csp() {
    let s = format!(
        "{}\n```gmd:image\nresource: sample.png\nalt: Pixel\n```",
        columns()
    );
    let mut bytes = Vec::new();
    {
        let mut e = png::Encoder::new(&mut bytes, 1, 1);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        w.write_image_data(&[0, 0, 255]).unwrap();
        w.finish().unwrap();
    }
    let z = pack(s.as_bytes(), &[("sample.png", &bytes)]).unwrap();
    let h = Package::open(&z).unwrap().render_html().unwrap();
    assert!(h.contains("img-src data:;"));
    assert!(h.contains("style-src 'sha256-"));
    assert!(h.contains("default-src 'none'"));
    assert!(h.contains("<img src=\"data:image/png;base64,"));
}
#[test]
fn generated_layouts_keep_source_order() {
    for n in 2..=12 {
        let panels = (0..n)
            .map(|i| format!("panel: Panel {i}\ntext: Item {i}\n"))
            .collect::<String>();
        let s = source(
            "grid",
            &format!("title: X\ncolumns: 4\n{}", panels.trim_end()),
        );
        let h = Document::parse(s.as_bytes())
            .unwrap()
            .render_html()
            .unwrap();
        let positions = (0..n)
            .map(|i| h.find(&format!("<h3>Panel {i}</h3>")).unwrap())
            .collect::<Vec<_>>();
        assert!(positions.windows(2).all(|p| p[0] < p[1]));
    }
}
