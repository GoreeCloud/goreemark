use ed25519_dalek::SigningKey;
use goreemark::{
    authentication::{
        AuthError, AuthenticatedPackage, TrustedKey, MAX_PUBLIC_KEY, MAX_SIGNATURE, NAMESPACE,
    },
    package, MARKER,
};
use ssh_key::{HashAlg, LineEnding, PrivateKey};

// Deterministic public test vectors only, not credentials or production keys.
fn signer(seed: u8) -> PrivateKey {
    let key = SigningKey::from_bytes(&[seed; 32]);
    let pair = ssh_key::private::Ed25519Keypair::from(key);
    PrivateKey::new(ssh_key::private::KeypairData::Ed25519(pair), "test-only").unwrap()
}
fn package_bytes() -> Vec<u8> {
    package::pack(
        format!("{MARKER}\n# Synthetic document\n").as_bytes(),
        &[("note.txt", b"fixture")],
    )
    .unwrap()
}
fn trust(key: &PrivateKey) -> TrustedKey {
    TrustedKey::parse(key.public_key().to_openssh().unwrap().as_bytes()).unwrap()
}
fn signature(key: &PrivateKey, bytes: &[u8], namespace: &str, hash: HashAlg) -> Vec<u8> {
    key.sign(namespace, hash, bytes)
        .unwrap()
        .to_pem(LineEnding::LF)
        .unwrap()
        .into_bytes()
}
#[test]
fn exact_archive_and_trusted_signer() {
    let key = signer(7);
    let bytes = package_bytes();
    let trusted = trust(&key);
    let sig = signature(&key, &bytes, NAMESPACE, HashAlg::Sha512);
    let verified = AuthenticatedPackage::open(&bytes, &sig, &trusted).unwrap();
    assert_eq!(verified.signer_fingerprint(), trusted.fingerprint());
    assert_eq!(
        verified.package().get("resources/note.txt").unwrap(),
        b"fixture"
    );
    assert!(verified
        .package()
        .render_html()
        .unwrap()
        .contains("Synthetic document"));
}
#[test]
fn wrong_key_and_wrong_domain_denied() {
    let key = signer(7);
    let bytes = package_bytes();
    let trusted = trust(&key);
    let wrong = trust(&signer(8));
    let sig = signature(&key, &bytes, NAMESPACE, HashAlg::Sha512);
    assert_eq!(
        AuthenticatedPackage::open(&bytes, &sig, &wrong).unwrap_err(),
        AuthError::Untrusted
    );
    let sig = signature(&key, &bytes, "file", HashAlg::Sha512);
    assert_eq!(
        AuthenticatedPackage::open(&bytes, &sig, &trusted).unwrap_err(),
        AuthError::Profile
    );
    let sig = signature(&key, &bytes, NAMESPACE, HashAlg::Sha256);
    assert_eq!(
        AuthenticatedPackage::open(&bytes, &sig, &trusted).unwrap_err(),
        AuthError::Profile
    );
}
#[test]
fn content_and_signature_tampering_denied() {
    let key = signer(7);
    let bytes = package_bytes();
    let trusted = trust(&key);
    let sig = signature(&key, &bytes, NAMESPACE, HashAlg::Sha512);
    let changed = package::pack(
        format!("{MARKER}\n# Edited\n").as_bytes(),
        &[("note.txt", b"fixture")],
    )
    .unwrap();
    assert_eq!(
        AuthenticatedPackage::open(&changed, &sig, &trusted).unwrap_err(),
        AuthError::Invalid
    );
    let changed = package::pack(
        format!("{MARKER}\n# Synthetic document\n").as_bytes(),
        &[("note.txt", b"changed")],
    )
    .unwrap();
    assert_eq!(
        AuthenticatedPackage::open(&changed, &sig, &trusted).unwrap_err(),
        AuthError::Invalid
    );
    let mut altered = sig.clone();
    let i = altered.len() / 2;
    altered[i] = if altered[i] == b'A' { b'B' } else { b'A' };
    assert!(AuthenticatedPackage::open(&bytes, &altered, &trusted).is_err());
}
#[test]
fn signature_does_not_admit_invalid_package() {
    let key = signer(7);
    let bytes = b"not a zip archive";
    let trusted = trust(&key);
    let sig = signature(&key, bytes, NAMESPACE, HashAlg::Sha512);
    assert!(matches!(
        AuthenticatedPackage::open(bytes, &sig, &trusted),
        Err(AuthError::Package(_))
    ));
}
#[test]
fn malformed_inputs_and_limits() {
    let key = signer(7);
    let bytes = package_bytes();
    let trusted = trust(&key);
    for bad in [
        b"".as_slice(),
        b"not a signature",
        b"-----BEGIN SSH SIGNATURE-----\nAAAA\n-----END SSH SIGNATURE-----\nextra",
    ] {
        assert!(AuthenticatedPackage::open(&bytes, bad, &trusted).is_err());
    }
    assert_eq!(
        AuthenticatedPackage::open(&bytes, &vec![0; MAX_SIGNATURE + 1], &trusted).unwrap_err(),
        AuthError::Limit
    );
    assert_eq!(
        TrustedKey::parse(&vec![0; MAX_PUBLIC_KEY + 1]).unwrap_err(),
        AuthError::Limit
    );
    let public = key.public_key().to_openssh().unwrap();
    assert!(TrustedKey::parse(format!("{public}\n{public}").as_bytes()).is_err());
    assert!(TrustedKey::parse(format!("command=\"x\" {public}").as_bytes()).is_err());
}
#[test]
fn weak_public_key_denied() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let mut blob = vec![0, 0, 0, 11];
    blob.extend(b"ssh-ed25519");
    blob.extend([0, 0, 0, 32]);
    blob.extend([1]);
    blob.extend([0; 31]);
    let public = format!("ssh-ed25519 {}", STANDARD.encode(blob));
    assert_eq!(
        TrustedKey::parse(public.as_bytes()).unwrap_err(),
        AuthError::Key
    );
}
#[test]
fn generated_archive_mutations_denied() {
    let key = signer(7);
    let bytes = package_bytes();
    let trusted = trust(&key);
    let sig = signature(&key, &bytes, NAMESPACE, HashAlg::Sha512);
    let mut state = 0x12345678u32;
    for _ in 0..250 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut changed = bytes.clone();
        let i = state as usize % changed.len();
        changed[i] ^= 1;
        assert_eq!(
            AuthenticatedPackage::open(&changed, &sig, &trusted).unwrap_err(),
            AuthError::Invalid
        );
    }
}

#[test]
fn unsupported_version_and_oversized_wire_length_are_denied() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let key = signer(7);
    let bytes = package_bytes();
    let trusted = trust(&key);
    let sig = signature(&key, &bytes, NAMESPACE, HashAlg::Sha512);
    let armor = std::str::from_utf8(&sig).unwrap();
    let encoded = armor
        .lines()
        .filter(|l| !l.starts_with("-----"))
        .collect::<String>();
    let raw = STANDARD.decode(encoded).unwrap();
    let armor = |data: &[u8]| {
        let encoded = STANDARD.encode(data);
        let mut text = String::from("-----BEGIN SSH SIGNATURE-----\n");
        for line in encoded.as_bytes().chunks(70) {
            text.push_str(std::str::from_utf8(line).unwrap());
            text.push('\n');
        }
        text.push_str("-----END SSH SIGNATURE-----\n");
        text
    };
    let mut invalid = raw.clone();
    invalid[6..10].copy_from_slice(&0u32.to_be_bytes());
    assert!(AuthenticatedPackage::open(&bytes, armor(&invalid).as_bytes(), &trusted).is_err());
    let mut invalid = raw.clone();
    invalid[10..14].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(AuthenticatedPackage::open(&bytes, armor(&invalid).as_bytes(), &trusted).is_err());
}
