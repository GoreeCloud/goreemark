use goreemark::{
    editor, migration, package,
    sdk::{self, PreviewInput, Trust},
    Document, MAX_SOURCE,
};
#[test]
fn reversible_markdown_bytes_and_semantics() {
    for original in [
        "",
        "# Heading\n\nHello **world**.\n",
        "é\r\n\r\nText\r\n",
        "    code\n",
        "[label][ref]\n\n[ref]: https://example.invalid\n",
        "<b>literal</b>\n",
    ] {
        let candidate = migration::import_markdown(original.as_bytes()).unwrap();
        assert_eq!(
            migration::export_markdown(candidate.as_bytes()).unwrap(),
            original.as_bytes()
        );
        assert_eq!(
            Document::parse(original.as_bytes())
                .unwrap()
                .render_html()
                .unwrap(),
            Document::parse(candidate.as_bytes())
                .unwrap()
                .render_html()
                .unwrap()
        );
    }
}
#[test]
fn semantic_activation_and_invalid_sources_denied() {
    for source in [
        "~~strike~~\n",
        "- [x] done\n",
        "a | b\n-- | --\n1 | 2\n",
        "```gmd:calc\nshow 2\n```\n",
        "<!-- goreemark:0.1 -->\nHi",
        "<!-- goreemark:9 -->\nHi",
    ] {
        assert!(
            migration::import_markdown(source.as_bytes()).is_err(),
            "{source}"
        );
    }
    assert!(migration::import_markdown(&[255]).is_err());
    assert!(migration::import_markdown(&vec![b'x'; MAX_SOURCE]).is_err());
    assert!(migration::export_markdown(b"# not an envelope").is_err());
}
#[test]
fn revision_and_header_guard() {
    let before = b"<!-- goreemark:0.1 -->\n<!-- gmd:meta\ntitle: Test\n-->\n# Original\r\n";
    let after = b"<!-- goreemark:0.1 -->\n<!-- gmd:meta\ntitle: Test\n-->\n# Edited\r\n";
    let digest = editor::revision(before);
    assert_eq!(
        editor::prepare(before, &digest, after).unwrap().as_bytes(),
        after
    );
    assert_eq!(
        editor::prepare(before, &digest, before).unwrap().as_bytes(),
        before
    );
    assert_eq!(
        editor::prepare(after, &digest, before),
        Err(editor::EditError::Conflict)
    );
    let changed = b"<!-- goreemark:0.1 -->\n<!-- gmd:meta\ntitle: Other\n-->\n# Edited\r\n";
    assert_eq!(
        editor::prepare(before, &digest, changed),
        Err(editor::EditError::Header)
    );
    assert!(editor::prepare(
        before,
        &digest,
        b"<!-- goreemark:0.1 -->\n```gmd:calc\nshow 1 / 0\n```"
    )
    .is_err());
}
#[test]
fn sdk_source_and_package_match_without_fallback() {
    let src = b"<!-- goreemark:0.1 -->\n# Hello\n\n**Test**\n";
    let source = sdk::preview(PreviewInput::Source(src)).unwrap();
    assert_eq!(source.trust, Trust::Source);
    let archive = package::pack(src, &[]).unwrap();
    let packed = sdk::preview(PreviewInput::Package(&archive)).unwrap();
    assert_eq!(packed.trust, Trust::IntegrityOnly);
    assert_eq!(source.document, packed.document);
    let json: serde_json::Value = serde_json::from_slice(&packed.into_json().unwrap()).unwrap();
    assert_eq!(json["version"], 1);
    assert!(sdk::preview(PreviewInput::Package(src)).is_err());
    assert!(sdk::preview(PreviewInput::Source(&archive)).is_err());
}

#[test]
#[allow(deprecated)]
fn sdk_all_protected_modes_and_denial() {
    use age::secrecy::ExposeSecret;
    use ed25519_dalek::SigningKey;
    use goreemark::{
        authentication::{TrustedKey, NAMESPACE},
        confidential::{self, Identity},
    };
    use ssh_key::{HashAlg, LineEnding, PrivateKey};
    let archive = package::pack(b"<!-- goreemark:0.1 -->\n# Synthetic\n", &[]).unwrap();
    let key = PrivateKey::new(
        ssh_key::private::KeypairData::Ed25519(ssh_key::private::Ed25519Keypair::from(
            SigningKey::from_bytes(&[17; 32]),
        )),
        "test-only",
    )
    .unwrap();
    let trusted = TrustedKey::parse(key.public_key().to_openssh().unwrap().as_bytes()).unwrap();
    let sig = key
        .sign(NAMESPACE, HashAlg::Sha512, &archive)
        .unwrap()
        .to_pem(LineEnding::LF)
        .unwrap();
    let identity = age::x25519::Identity::generate();
    let recipient = identity.to_public().to_string();
    let admitted = Identity::parse(identity.to_string().expose_secret().as_bytes()).unwrap();
    let wrong = Identity::parse(
        age::x25519::Identity::generate()
            .to_string()
            .expose_secret()
            .as_bytes(),
    )
    .unwrap();
    let encrypted = confidential::encrypt(&archive, &[&recipient]).unwrap();
    let baseline = sdk::preview(PreviewInput::Package(&archive)).unwrap();
    let signed = sdk::preview(PreviewInput::Authenticated {
        archive: &archive,
        signature: sig.as_bytes(),
        trusted: &trusted,
    })
    .unwrap();
    assert_eq!(
        signed.trust,
        Trust::Authenticated(trusted.fingerprint().to_string())
    );
    let decrypted = sdk::preview(PreviewInput::Encrypted {
        envelope: &encrypted,
        identity: &admitted,
    })
    .unwrap();
    assert_eq!(decrypted.trust, Trust::Decrypted);
    let both = sdk::preview(PreviewInput::EncryptedAuthenticated {
        envelope: &encrypted,
        identity: &admitted,
        signature: sig.as_bytes(),
        trusted: &trusted,
    })
    .unwrap();
    assert_eq!(
        both.trust,
        Trust::DecryptedAuthenticated(trusted.fingerprint().to_string())
    );
    assert_eq!(signed.document, baseline.document);
    assert_eq!(decrypted.document, baseline.document);
    assert_eq!(both.document, baseline.document);
    assert!(sdk::preview(PreviewInput::Encrypted {
        envelope: &encrypted,
        identity: &wrong
    })
    .is_err());
    assert!(sdk::preview(PreviewInput::Authenticated {
        archive: &archive,
        signature: b"invalid",
        trusted: &trusted
    })
    .is_err());
    assert!(sdk::preview(PreviewInput::EncryptedAuthenticated {
        envelope: &encrypted,
        identity: &admitted,
        signature: b"invalid",
        trusted: &trusted
    })
    .is_err());
}
