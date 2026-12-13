use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
#[test]
fn cli_round_trip_and_denial() {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("goreemark-test-{}-{n}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("example.gmd");
    let bytes = b"<!-- goreemark:0.1 -->\r\n# Hello\r\n";
    fs::write(&path, bytes).unwrap();
    let bin = env!("CARGO_BIN_EXE_goreemark");
    let run = |cmd: &str| Command::new(bin).arg(cmd).arg(&path).output().unwrap();
    assert!(run("validate").status.success());
    let structure = run("structure");
    assert!(structure.status.success());
    assert!(String::from_utf8(structure.stdout)
        .unwrap()
        .contains("Container(Heading(H1))"));
    assert_eq!(run("source").stdout, bytes);
    assert!(String::from_utf8(run("render").stdout)
        .unwrap()
        .contains("<h1>Hello</h1>"));
    assert!(!run("unknown").status.success());
    fs::write(&path, b"<!-- goreemark:9 -->").unwrap();
    assert!(!run("validate").status.success());
    assert!(run("render").stdout.is_empty());
    assert_eq!(fs::read(&path).unwrap(), b"<!-- goreemark:9 -->");
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}
