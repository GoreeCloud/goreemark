use base64::{engine::general_purpose::STANDARD, Engine};
use goreemark::{
    media::MediaError,
    package::{pack, Package},
    Document, Error, MARKER,
};
fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().unwrap();
        wr.write_image_data(&vec![128; w as usize * h as usize * 3])
            .unwrap();
        wr.finish().unwrap();
    }
    out
}
fn doc(name: &str, alt: &str) -> String {
    format!("{MARKER}\r\n\r\n```gmd:image\r\nresource: {name}\r\nalt: {alt}\r\ncaption: Example & caption\r\n```\r\n")
}
fn render(s: &str, items: &[(&str, &[u8])]) -> Result<String, Error> {
    let z = pack(s.as_bytes(), items).unwrap();
    Package::open(&z).unwrap().render_html()
}
#[test]
fn package_png_and_standalone_fallback() {
    let s = doc("sample.png", "Café \" <tag> & '");
    let d = Document::parse(s.as_bytes()).unwrap();
    let plain = d.render_html().unwrap();
    assert!(plain.contains("Café"));
    assert!(!plain.contains("<img"));
    assert!(!plain.contains("img-src data:"));
    let bytes = png(2, 3);
    let h = render(&s, &[("sample.png", &bytes)]).unwrap();
    assert!(h.contains("img-src data:"));
    assert!(h.contains("width=\"2\" height=\"3\" alt=\"Café &quot; &lt;tag&gt; &amp; &#39;\""));
    assert!(h.contains("<figcaption>Example &amp; caption</figcaption>"));
    let raw = h
        .split("data:image/png;base64,")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let decoded = STANDARD.decode(raw).unwrap();
    let mut r = png::Decoder::new(std::io::Cursor::new(decoded))
        .read_info()
        .unwrap();
    let mut out = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut out).unwrap();
    assert_eq!((i.width, i.height), (2, 3));
    assert_eq!(out, vec![128; 18]);
    assert_eq!(d.source(), s);
}
#[test]
fn missing_and_invalid_media_fail_closed() {
    let s = doc("sample.png", "Example");
    assert_eq!(
        render(&s, &[]),
        Err(Error::InvalidMedia(MediaError::Missing))
    );
    assert_eq!(
        render(&s, &[("sample.png", b"<svg onload='x'/>")]),
        Err(Error::InvalidMedia(MediaError::Format))
    );
    let mut p = png(1, 1);
    p.push(0);
    assert_eq!(
        render(&s, &[("sample.png", &p)]),
        Err(Error::InvalidMedia(MediaError::Format))
    );
    let mut p = png(1, 1);
    p[29] ^= 1;
    assert_eq!(
        render(&s, &[("sample.png", &p)]),
        Err(Error::InvalidMedia(MediaError::Decode))
    );
    let p = png(513, 1);
    assert_eq!(
        render(&s, &[("sample.png", &p)]),
        Err(Error::InvalidMedia(MediaError::Limit))
    );
}
#[test]
fn names_and_alt_are_strict() {
    for name in [
        "../x.png",
        "https://example.org/x.png",
        "file:x.png",
        "x.svg",
        "x.PNG",
        "x.png?foo",
        "resources/x.png",
        "x..png",
        "a/b.png",
        "con.png",
    ] {
        assert!(
            Document::parse(doc(name, "Alt").as_bytes()).is_err(),
            "{name}"
        );
    }
    assert!(Document::parse(doc("x.png", "").as_bytes()).is_err());
}
#[test]
fn ordinary_markdown_images_are_never_admitted() {
    let s=format!("{MARKER}\n![external](https://example.org/a.png)\n\n![local](resources/sample.png)\n\n<img src='data:image/png;base64,x'>");
    let h = render(&s, &[("sample.png", &png(1, 1))]).unwrap();
    assert!(!h.contains("<img"));
    assert!(!h.contains("img-src data:"));
    assert!(h.contains("[Image: external]"));
}
#[test]
fn repeated_references_are_bounded() {
    let s = format!(
        "{MARKER}\n{}",
        "```gmd:image\nresource: x.png\nalt: X\n```\n\n".repeat(9)
    );
    assert!(Document::parse(s.as_bytes()).is_err());
}
#[test]
fn ancillary_and_animated_chunks_denied() {
    let s = doc("sample.png", "Example");
    let mut p = png(1, 1);
    // Valid PNG with injected ancillary chunk is rejected before decoding.
    let chunk = [0, 0, 0, 0, b't', b'E', b'X', b't', 0, 0, 0, 0];
    p.splice(33..33, chunk);
    assert_eq!(
        render(&s, &[("sample.png", &p)]),
        Err(Error::InvalidMedia(MediaError::Format))
    );
}
#[test]
fn invalid_guarded_edit_and_nonoptin() {
    use goreemark::structure::Edit;
    let s = doc("sample.png", "Example");
    let d = Document::parse(s.as_bytes()).unwrap();
    let i = s.find("sample.png").unwrap();
    assert!(d
        .edited(&[Edit {
            span: i..i + 10,
            expected: "sample.png",
            replacement: "bad.svg"
        }])
        .is_err());
    let ordinary = s.split_once('\n').unwrap().1;
    let d = Document::parse(ordinary.as_bytes()).unwrap();
    assert!(d.visuals().is_empty());
}

#[test]
fn aggregate_embedding_budget_and_rgba() {
    let mut pixels = vec![0; 256 * 256 * 4];
    let mut state = 0x55a24b12u32;
    for b in &mut pixels {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        *b = (state >> 24) as u8;
    }
    let mut p = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut p, 256, 256);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut w = encoder.write_header().unwrap();
        w.write_image_data(&pixels).unwrap();
        w.finish().unwrap();
    }
    let s = doc("sample.png", "RGBA");
    let h = render(&s, &[("sample.png", &p)]).unwrap();
    assert!(h.contains("width=\"256\" height=\"256\""));
    let s = format!(
        "{MARKER}\n{}",
        "```gmd:image\nresource: sample.png\nalt: Example\n```\n\n".repeat(8)
    );
    assert_eq!(render(&s, &[("sample.png", &p)]), Err(Error::OutputLimit));
}

#[test]
fn generated_png_mutations_do_not_panic() {
    let s = doc("sample.png", "Example");
    let original = png(4, 4);
    let mut state = 0x4182ae52u32;
    for _ in 0..250 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut p = original.clone();
        let i = state as usize % p.len();
        p[i] ^= 1;
        assert!(
            render(&s, &[("sample.png", &p)]).is_err(),
            "mutated byte {i}"
        );
    }
}
