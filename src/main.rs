#![forbid(unsafe_code)]
use goreemark::{Document, MAX_SOURCE};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

fn read_source(path: &Path) -> Result<Vec<u8>, String> {
    // Reject directories, symlinks and special files. The CLI accepts trusted
    // local paths only; concurrent pathname replacement is not sandboxed.
    let m = std::fs::symlink_metadata(path).map_err(|_| "cannot inspect input file")?;
    if !m.is_file() {
        return Err("input must be a regular, non-symlink file".into());
    }
    if m.len() > MAX_SOURCE as u64 {
        return Err("source exceeds byte limit".into());
    }
    let file = File::open(path).map_err(|_| "cannot open input file")?;
    let mut bytes = Vec::new();
    file.take((MAX_SOURCE + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "cannot read input file")?;
    if bytes.len() > MAX_SOURCE {
        return Err("source exceeds byte limit".into());
    }
    Ok(bytes)
}
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("goreemark <validate|inspect|render|source|structure> FILE\nOutput is stdout only. render emits inert HTML. source preserves exact UTF-8 bytes.");
        return Ok(());
    }
    if args.len() == 1 && args[0] == "--version" {
        println!("goreemark {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.len() != 2 {
        return Err("usage: goreemark <validate|inspect|render|source|structure> FILE".into());
    }
    let command = args[0].to_str().ok_or("invalid command")?;
    if !matches!(
        command,
        "validate" | "inspect" | "render" | "source" | "structure"
    ) {
        return Err("unknown command".into());
    }
    let bytes = read_source(Path::new(&args[1]))?;
    let doc = Document::parse(&bytes).map_err(|e| e.to_string())?;
    let mut out = io::stdout().lock();
    match command {
        "validate" => writeln!(out, "valid {:?} ({} bytes)", doc.profile(), bytes.len()),
        "inspect" => {
            writeln!(
                out,
                "profile={:?}\nbytes={}\ncomponents={}",
                doc.profile(),
                bytes.len(),
                doc.components().len()
            )
            .map_err(|_| "output failed")?;
            for b in doc.components() {
                writeln!(out, "{:?} {}..{}", b.kind, b.span.start, b.span.end)
                    .map_err(|_| "output failed")?;
            }
            Ok(())
        }
        "structure" => {
            writeln!(
                out,
                "nodes={}\nsegments={}",
                doc.structure().nodes().len(),
                doc.structure().segments().len()
            )
            .map_err(|_| "output failed")?;
            for (i, node) in doc.structure().nodes().iter().enumerate() {
                writeln!(
                    out,
                    "{} {:?} parent={:?} {}..{}",
                    i, node.kind, node.parent, node.span.start, node.span.end
                )
                .map_err(|_| "output failed")?;
            }
            Ok(())
        }
        "render" => out.write_all(doc.render_html().map_err(|e| e.to_string())?.as_bytes()),
        "source" => out.write_all(doc.source().as_bytes()),
        _ => unreachable!(),
    }
    .map_err(|_| "output failed".into())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("goreemark: {e}");
            ExitCode::from(1)
        }
    }
}
