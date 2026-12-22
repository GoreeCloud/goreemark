use goreemark::{
    editor,
    identity::{self, IdentityError},
    metadata::Key,
    Document, Error, MARKER, MAX_SOURCE,
};
const ID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";
const OTHER: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

#[test]
fn canonical_random_uuid_only() {
    assert!(identity::valid(ID));
    for bad in [
        "",
        "0F8FAD5B-D9CB-469F-A165-70867728950E",
        "0f8fad5b-d9cb-169f-a165-70867728950e", // version 1: time and host
        "0f8fad5b-d9cb-769f-a165-70867728950e", // version 7: time
        "0f8fad5b-d9cb-469f-c165-70867728950e",
        "{0f8fad5b-d9cb-469f-a165-70867728950e}",
        "0f8fad5bd9cb469fa16570867728950e",
        "0f8fad5b-d9cb-469f-a165-70867728950",
        "0f8fad5b-d9cb-469f-a165-70867728950g",
    ] {
        assert!(!identity::valid(bad), "{bad}");
        let s = format!("{MARKER}\n<!-- gmd:meta\nid: {bad}\n-->\n");
        assert_eq!(
            Document::parse(s.as_bytes()).unwrap_err(),
            Error::InvalidMetadata
        );
    }
    for seed in 0..=255u8 {
        assert!(identity::valid(&identity::from_random([seed; 16])));
    }
    assert_eq!(
        identity::from_random([0xff; 16]),
        "ffffffff-ffff-4fff-bfff-ffffffffffff"
    );
}
#[test]
fn assign_and_remove_restore_exact_bytes() {
    for newline in ["\n", "\r\n"] {
        for source in [
            format!("{MARKER}|# Café||text"),
            format!("{MARKER}|"),
            format!("{MARKER}|<!-- gmd:meta|title: id: x|tags: a, b|-->|# Body|id: not metadata|"),
        ] {
            let source = source.replace('|', newline);
            assert_eq!(identity::get(source.as_bytes()), Ok(None));
            let named = identity::assign(source.as_bytes(), ID).unwrap();
            assert_eq!(identity::get(named.as_bytes()), Ok(Some(ID.into())));
            assert_eq!(
                named.len() - named.replace('\r', "").len() > 0,
                newline == "\r\n"
            );
            let a = Document::parse(source.as_bytes()).unwrap();
            let b = Document::parse(named.as_bytes()).unwrap();
            assert_eq!(a.render_html(), b.render_html());
            assert!(!b.render_html().unwrap().contains(ID));
            assert_eq!(a.metadata().get(Key::Title), b.metadata().get(Key::Title));
            assert_eq!(identity::remove(named.as_bytes()).unwrap(), source);
            let renewed = identity::renew(named.as_bytes(), OTHER).unwrap();
            assert_eq!(renewed, named.replace(ID, OTHER));
        }
    }
    // A marker with no line ending gains only the line ending the header needs.
    let named = identity::assign(MARKER.as_bytes(), ID).unwrap();
    assert_eq!(named, format!("{MARKER}\n<!-- gmd:meta\nid: {ID}\n-->\n"));
}
#[test]
fn refusals_return_no_candidate() {
    let plain = format!("{MARKER}\n# A\n");
    let named = identity::assign(plain.as_bytes(), ID).unwrap();
    assert_eq!(
        identity::assign(named.as_bytes(), OTHER),
        Err(IdentityError::Present)
    );
    assert_eq!(
        identity::renew(named.as_bytes(), ID),
        Err(IdentityError::Present)
    );
    assert_eq!(
        identity::remove(plain.as_bytes()),
        Err(IdentityError::Missing)
    );
    assert_eq!(
        identity::renew(plain.as_bytes(), ID),
        Err(IdentityError::Missing)
    );
    assert_eq!(
        identity::assign(plain.as_bytes(), "x"),
        Err(IdentityError::Format)
    );
    assert_eq!(
        identity::assign(b"# Markdown", ID),
        Err(IdentityError::Profile)
    );
    assert_eq!(identity::get(b"\xff"), Err(IdentityError::Source));
    let full = format!("{MARKER}\n{}", "x".repeat(MAX_SOURCE - MARKER.len() - 1));
    assert_eq!(
        identity::assign(full.as_bytes(), ID),
        Err(IdentityError::Fidelity)
    );
    let twice = named.replace(&format!("id: {ID}\n"), &format!("id: {ID}\nid: {OTHER}\n"));
    assert_eq!(
        Document::parse(twice.as_bytes()).unwrap_err(),
        Error::InvalidMetadata
    );
}
#[test]
fn guarded_edits_cannot_change_identity() {
    let named = identity::assign(format!("{MARKER}\n# A\n").as_bytes(), ID).unwrap();
    let revision = editor::revision(named.as_bytes());
    let edited = named.replace("# A", "# B");
    let result = editor::prepare(named.as_bytes(), &revision, edited.as_bytes()).unwrap();
    assert_eq!(identity::get(result.as_bytes()), Ok(Some(ID.into())));
    for changed in [
        named.replace(ID, OTHER),
        identity::remove(named.as_bytes()).unwrap(),
    ] {
        assert_eq!(
            editor::prepare(named.as_bytes(), &revision, changed.as_bytes()),
            Err(editor::EditError::Header)
        );
    }
}
