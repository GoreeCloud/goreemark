use goreemark::{
    package::{self, Package, PackageError, MAX_RESOURCE, MAX_RESOURCES, MAX_TOTAL},
    MARKER,
};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};
fn doc() -> String {
    format!("{MARKER}\r\n# Café\r\n")
}
#[test]
fn deterministic_roundtrip_and_sha256() {
    let d = doc();
    let a = package::pack(d.as_bytes(), &[("z.bin", b"abc"), ("a.txt", b"")]).unwrap();
    let b = package::pack(d.as_bytes(), &[("a.txt", b""), ("z.bin", b"abc")]).unwrap();
    assert_eq!(a, b);
    let p = Package::open(&a).unwrap();
    assert_eq!(p.document(), d.as_bytes());
    assert_eq!(p.get("resources/z.bin").unwrap(), b"abc");
    assert_eq!(
        p.entries()[2].sha256,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(p.get("resources/a.txt").unwrap(), b"");
    assert_eq!(p.get("manifest.txt").unwrap_err(), PackageError::Missing);
}
#[test]
fn rejects_names_and_duplicates() {
    let d = doc();
    for name in [
        "../x", "a/b", "a\\b", "/a", "C:x", "A.txt", ".hidden", "a..b", "a.", "con.txt", "nul",
        "lpt1.bin", "é", "a\0b", "",
    ] {
        assert_eq!(
            package::pack(d.as_bytes(), &[(name, b"x")]).unwrap_err(),
            PackageError::Name,
            "{name:?}"
        );
    }
    assert_eq!(
        package::pack(d.as_bytes(), &[("a", b"x"), ("a", b"y")]).unwrap_err(),
        PackageError::Duplicate
    );
}
#[test]
fn limits_and_document_validation() {
    let d = doc();
    assert_eq!(
        package::pack(b"# plain", &[]).unwrap_err(),
        PackageError::Document
    );
    assert_eq!(
        package::pack(b"<!-- goreemark:0.1 -->\n```gmd:calc\nshow 1/0\n```", &[]).unwrap_err(),
        PackageError::Document
    );
    let big = vec![0; MAX_RESOURCE + 1];
    assert_eq!(
        package::pack(d.as_bytes(), &[("x", &big)]).unwrap_err(),
        PackageError::Limit
    );
    let names = (0..MAX_RESOURCES + 1)
        .map(|i| format!("x{i}"))
        .collect::<Vec<_>>();
    let r = names
        .iter()
        .map(|s| (s.as_str(), b"".as_slice()))
        .collect::<Vec<_>>();
    assert_eq!(
        package::pack(d.as_bytes(), &r).unwrap_err(),
        PackageError::Limit
    );
    let chunk = vec![0; MAX_TOTAL / 4];
    assert_eq!(
        package::pack(
            d.as_bytes(),
            &[("a", &chunk), ("b", &chunk), ("c", &chunk), ("d", &chunk)]
        )
        .unwrap_err(),
        PackageError::Limit
    );
}
fn raw_zip(items: &[(&str, &[u8])]) -> Vec<u8> {
    let mut w = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .unix_permissions(0o600);
    for (name, data) in items {
        w.start_file(*name, opts).unwrap();
        w.write_all(data).unwrap();
    }
    w.finish().unwrap().into_inner()
}
#[test]
fn invalid_archive_entries_and_manifest() {
    let d = doc();
    for name in [
        "../escape",
        "/abs",
        "resources/../../escape",
        "resources/a/b",
        "resources/A",
        "resources/con",
        "other",
    ] {
        let z = raw_zip(&[
            ("manifest.txt", b"gmdx:1\n"),
            ("document.gmd", d.as_bytes()),
            (name, b"x"),
        ]);
        assert_eq!(Package::open(&z).unwrap_err(), PackageError::Name);
    }
    let z = raw_zip(&[
        ("manifest.txt", b"gmdx:2\n"),
        ("document.gmd", d.as_bytes()),
    ]);
    assert_eq!(Package::open(&z).unwrap_err(), PackageError::Manifest);
    let z = raw_zip(&[
        ("manifest.txt", b"gmdx:1\n"),
        ("document.gmd", d.as_bytes()),
    ]);
    assert_eq!(Package::open(&z).unwrap_err(), PackageError::Integrity);
}
#[test]
fn tamper_and_noncanonical_bytes_rejected() {
    let d = doc();
    let z = package::pack(d.as_bytes(), &[("a.txt", b"unique test resource bytes")]).unwrap();
    let i = z
        .windows(26)
        .position(|w| w == b"unique test resource bytes")
        .unwrap();
    let mut tampered = z.clone();
    tampered[i] ^= 1;
    assert!(Package::open(&tampered).is_err());
    let mut trailing = z.clone();
    trailing.extend(b"hidden");
    assert!(Package::open(&trailing).is_err());
    let mut prefixed = b"hidden".to_vec();
    prefixed.extend(&z);
    assert!(Package::open(&prefixed).is_err());
    for n in [0, 1, 20, z.len() - 1, z.len() / 2] {
        assert!(Package::open(&z[..n]).is_err());
    }
}
#[test]
fn denies_symlink_and_directory() {
    let d = doc();
    let mut w = ZipWriter::new(Cursor::new(Vec::new()));
    let o = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    w.start_file("manifest.txt", o).unwrap();
    w.write_all(b"gmdx:1\n").unwrap();
    w.start_file("document.gmd", o).unwrap();
    w.write_all(d.as_bytes()).unwrap();
    w.add_symlink("resources/link", "../outside", o).unwrap();
    assert_eq!(
        Package::open(&w.finish().unwrap().into_inner()).unwrap_err(),
        PackageError::Archive
    );
}
#[test]
fn generated_mutations_never_panic() {
    let z = package::pack(doc().as_bytes(), &[("a.txt", b"fixture")]).unwrap();
    let mut state = 0x3267b9d1u32;
    for _ in 0..500 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut mutated = z.clone();
        let index = state as usize % z.len();
        mutated[index] ^= 1;
        assert!(Package::open(&mutated).is_err(), "modified byte {index}");
    }
}

#[test]
fn footer_limits_and_unsupported_compression() {
    let z = package::pack(doc().as_bytes(), &[("a", b"x")]).unwrap();
    let mut bad = z.clone();
    let end = bad.len() - 22;
    bad[end + 8..end + 12].copy_from_slice(&[255, 255, 255, 255]);
    assert_eq!(Package::open(&bad).unwrap_err(), PackageError::Limit);
    let mut bad = z.clone();
    let local = bad.windows(4).position(|w| w == b"PK\x03\x04").unwrap();
    let central = bad.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    bad[local + 8..local + 10].copy_from_slice(&8u16.to_le_bytes());
    bad[central + 10..central + 12].copy_from_slice(&8u16.to_le_bytes());
    assert_eq!(Package::open(&bad).unwrap_err(), PackageError::Archive);
}
#[test]
fn digest_mismatch_even_with_valid_zip_crc() {
    let z = package::pack(doc().as_bytes(), &[("a", b"original")]).unwrap();
    let mut a = zip::ZipArchive::new(Cursor::new(z)).unwrap();
    let mut manifest = Vec::new();
    use std::io::Read;
    a.by_name("manifest.txt")
        .unwrap()
        .read_to_end(&mut manifest)
        .unwrap();
    let d = doc();
    let tampered = raw_zip(&[
        ("manifest.txt", &manifest),
        ("document.gmd", d.as_bytes()),
        ("resources/a", b"modified"),
    ]);
    assert_eq!(
        Package::open(&tampered).unwrap_err(),
        PackageError::Integrity
    );
}
#[test]
fn duplicate_zip_names_rejected() {
    let d = doc();
    let mut z = package::pack(d.as_bytes(), &[("a", b"x"), ("b", b"y")]).unwrap();
    let needle = b"resources/b";
    let positions = z
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, w)| (w == needle).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(positions.len(), 3); // manifest, local header, central header
    for i in positions.into_iter().skip(1) {
        z[i + needle.len() - 1] = b'a';
    }
    assert_eq!(Package::open(&z).unwrap_err(), PackageError::Duplicate);
}
