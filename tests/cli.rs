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
    let calc = b"<!-- goreemark:0.1 -->\n```gmd:calc\nlet price = 25\nshow price * 4\n```\n";
    fs::write(&path, calc).unwrap();
    assert!(run("validate").status.success());
    let output = run("render");
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("<pre>100</pre>"));
    assert_eq!(run("source").stdout, calc);
    assert!(!String::from_utf8(run("inspect").stdout)
        .unwrap()
        .contains("price"));
    let invalid = b"<!-- goreemark:0.1 -->\n```gmd:calc\nshow 100\nshow 1/0\n```\n";
    fs::write(&path, invalid).unwrap();
    let output = run("render");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("arithmetic"));
    assert_eq!(fs::read(&path).unwrap(), invalid);
    let visual =
        b"<!-- goreemark:0.1 -->\n```gmd:progress\nlabel: Reading\nvalue: 3\nmax: 5\n```\n";
    fs::write(&path, visual).unwrap();
    assert!(run("validate").status.success());
    let output = run("render");
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("<progress value=\"3\" max=\"5\">"));
    assert_eq!(run("source").stdout, visual);
    let invalid =
        b"<!-- goreemark:0.1 -->\n```gmd:progress\nlabel: Reading\nvalue: 3\nmax: 0\n```\n";
    fs::write(&path, invalid).unwrap();
    let output = run("render");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(fs::read(&path).unwrap(), invalid);
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn package_cli_roundtrip_and_fail_closed() {
    let dir = std::env::temp_dir().join(format!(
        "gmdx-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let doc = dir.join("test.gmd");
    let res = dir.join("resource.bin");
    let pkg = dir.join("test.gmdx");
    let body = b"<!-- goreemark:0.1 -->\r\n# Test\r\n";
    fs::write(&doc, body).unwrap();
    fs::write(&res, [0, 255, 1, 2]).unwrap();
    let bin = env!("CARGO_BIN_EXE_goreemark");
    let pack = || {
        Command::new(bin)
            .arg("pack")
            .arg(&doc)
            .arg(format!("sample.bin={}", res.display()))
            .output()
            .unwrap()
    };
    let result = pack();
    assert!(result.status.success(), "{:?}", result.stderr);
    assert_eq!(result.stdout, pack().stdout);
    fs::write(&pkg, &result.stdout).unwrap();
    let run = |cmd: &str, extra: &[&str]| {
        Command::new(bin)
            .arg(cmd)
            .arg(&pkg)
            .args(extra)
            .output()
            .unwrap()
    };
    assert!(run("package-verify", &[]).status.success());
    assert!(String::from_utf8(run("package-inspect", &[]).stdout)
        .unwrap()
        .contains("resources/sample.bin"));
    assert_eq!(run("package-get", &["document.gmd"]).stdout, body);
    assert_eq!(
        run("package-get", &["resources/sample.bin"]).stdout,
        [0, 255, 1, 2]
    );
    assert!(String::from_utf8(run("package-render", &[]).stdout)
        .unwrap()
        .contains("<h1>Test</h1>"));
    let bad = run("package-get", &["../outside"]);
    assert!(!bad.status.success());
    assert!(bad.stdout.is_empty());
    let mut z = result.stdout;
    z.push(0);
    fs::write(&pkg, &z).unwrap();
    let bad = run("package-get", &["document.gmd"]);
    assert!(!bad.status.success());
    assert!(bad.stdout.is_empty());
    assert_eq!(fs::read(&doc).unwrap(), body);
    fs::remove_dir_all(&dir).unwrap();
}
