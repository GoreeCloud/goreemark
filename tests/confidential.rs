#![allow(deprecated)]
use age::secrecy::ExposeSecret;
use goreemark::{
    confidential::{self, ConfidentialError, Identity},
    package, MARKER,
};
fn key() -> (String, Identity) {
    let id = age::x25519::Identity::generate();
    (
        id.to_public().to_string(),
        Identity::parse(id.to_string().expose_secret().as_bytes()).unwrap(),
    )
}
fn archive() -> Vec<u8> {
    package::pack(
        format!("{MARKER}\n# Synthetic private document\n").as_bytes(),
        &[("note.txt", b"synthetic resource")],
    )
    .unwrap()
}
#[test]
fn multi_recipient_recovery_and_randomness() {
    let (a, ka) = key();
    let (b, kb) = key();
    let p = archive();
    let c = confidential::encrypt(&p, &[&a, &b]).unwrap();
    assert_ne!(c, confidential::encrypt(&p, &[&a, &b]).unwrap());
    assert_eq!(&**confidential::decrypt(&c, &ka).unwrap(), &p);
    assert_eq!(&**confidential::decrypt(&c, &kb).unwrap(), &p);
    assert!(!c.windows(17).any(|x| x == b"synthetic resource"));
}
#[test]
fn wrong_identity_and_invalid_recipients() {
    let (a, _) = key();
    let (_, wrong) = key();
    let p = archive();
    let c = confidential::encrypt(&p, &[&a]).unwrap();
    assert_eq!(
        confidential::decrypt(&c, &wrong).unwrap_err(),
        ConfidentialError::Decrypt
    );
    assert_eq!(
        confidential::encrypt(&p, &[&a, &a]).unwrap_err(),
        ConfidentialError::Duplicate
    );
    assert_eq!(
        confidential::encrypt(&p, &["ssh-ed25519 abc"]).unwrap_err(),
        ConfidentialError::Recipient
    );
    assert!(confidential::encrypt(&p, &[]).is_err());
    assert!(confidential::encrypt(&p, &[a.as_str(); 9]).is_err());
    assert!(confidential::encrypt(b"not zip", &[&a]).is_err());
}
#[test]
fn malformed_truncated_and_appended_envelopes() {
    let (a, ka) = key();
    let p = archive();
    let c = confidential::encrypt(&p, &[&a]).unwrap();
    for n in [0, 1, 20, c.len() / 2, c.len() - 1] {
        assert!(confidential::decrypt(&c[..n], &ka).is_err());
    }
    let mut changed = c.clone();
    changed.push(0);
    assert!(confidential::decrypt(&changed, &ka).is_err());
    let mut changed = c.clone();
    let i = changed.len() - 1;
    changed[i] ^= 1;
    assert!(confidential::decrypt(&changed, &ka).is_err());
    assert!(confidential::decrypt(&p, &ka).is_err());
    assert!(confidential::decrypt(&vec![0; confidential::MAX_CIPHERTEXT + 1], &ka).is_err());
}
#[test]
fn invalid_plaintext_and_profile() {
    let id = age::x25519::Identity::generate();
    let k = Identity::parse(id.to_string().expose_secret().as_bytes()).unwrap();
    let c = age::encrypt(&id.to_public(), b"not a package").unwrap();
    assert!(matches!(
        confidential::decrypt(&c, &k),
        Err(ConfidentialError::Package(_))
    ));
    let mut header = b"age-encryption.org/v1\n".to_vec();
    header.extend(vec![b'A'; confidential::MAX_HEADER]);
    assert!(confidential::decrypt(&header, &k).is_err());
    assert!(Identity::parse(b"not a key").is_err());
    let secret = id.to_string();
    let two = format!("{}\n{}", secret.expose_secret(), secret.expose_secret());
    assert!(Identity::parse(two.as_bytes()).is_err());
}
#[test]
fn generated_payload_mutations_denied() {
    let (a, ka) = key();
    let p = archive();
    let c = confidential::encrypt(&p, &[&a]).unwrap();
    let mut state = 0xa123f1u32;
    for _ in 0..100 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut changed = c.clone();
        let i = changed.len() - 64 + (state as usize % 64);
        changed[i] ^= 1;
        assert!(confidential::decrypt(&changed, &ka).is_err());
    }
}

#[test]
fn multichunk_truncation_and_final_authentication() {
    let (a, k) = key();
    let payload = vec![42; 200_000];
    let doc = format!("{MARKER}\n# Large fixture\n");
    let p = package::pack(doc.as_bytes(), &[("data.bin", &payload)]).unwrap();
    let c = confidential::encrypt(&p, &[&a]).unwrap();
    assert_eq!(&**confidential::decrypt(&c, &k).unwrap(), &p);
    for cut in [65536, 131072, c.len() - 16] {
        assert!(confidential::decrypt(&c[..cut], &k).is_err());
    }
}
