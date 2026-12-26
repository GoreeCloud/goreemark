#![forbid(unsafe_code)]
use goreemark::{
    package::{self, Package},
    Document, MAX_SOURCE,
};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

fn read_bounded(path: &Path, max: usize) -> Result<Vec<u8>, String> {
    // Reject directories, symlinks and special files. The CLI accepts trusted
    // local paths only; concurrent pathname replacement is not sandboxed.
    let m = std::fs::symlink_metadata(path).map_err(|_| "cannot inspect input file")?;
    if !m.is_file() {
        return Err("input must be a regular, non-symlink file".into());
    }
    if m.len() > max as u64 {
        return Err("input exceeds byte limit".into());
    }
    let file = File::open(path).map_err(|_| "cannot open input file")?;
    let mut bytes = Vec::new();
    file.take((max + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "cannot read input file")?;
    if bytes.len() > max {
        return Err("input exceeds byte limit".into());
    }
    Ok(bytes)
}
fn package_command(args: &[std::ffi::OsString]) -> Result<(), String> {
    let command = args
        .first()
        .and_then(|s| s.to_str())
        .ok_or("invalid command")?;
    let fail = |e: package::PackageError| e.to_string();
    let mut out = io::stdout().lock();
    if command == "pack" {
        if args.len() < 2 || args.len() > package::MAX_RESOURCES + 2 {
            return Err("usage: goreemark pack DOCUMENT [NAME=FILE ...]".into());
        }
        let document = read_bounded(Path::new(&args[1]), MAX_SOURCE)?;
        let mut resources = Vec::new();
        let mut total = document.len();
        for arg in &args[2..] {
            let arg = arg.to_str().ok_or("resource argument must be UTF-8")?;
            let (name, path) = arg.split_once('=').ok_or("expected NAME=FILE")?;
            let remaining = package::MAX_TOTAL
                .saturating_sub(total)
                .min(package::MAX_RESOURCE);
            let bytes = read_bounded(Path::new(path), remaining)?;
            total += bytes.len();
            resources.push((name, bytes));
        }
        let refs: Vec<_> = resources
            .iter()
            .map(|(name, bytes)| (*name, bytes.as_slice()))
            .collect();
        let bytes = package::pack(&document, &refs).map_err(fail)?;
        // Verify the producer output against the reader before writing stdout.
        Package::open(&bytes).map_err(fail)?;
        return out.write_all(&bytes).map_err(|_| "output failed".into());
    }
    let expected = if command == "package-get" { 3 } else { 2 };
    if args.len() != expected {
        return Err("usage: goreemark package-verify|package-inspect|package-render FILE; package-get FILE ENTRY".into());
    }
    let bytes = read_bounded(Path::new(&args[1]), package::MAX_ARCHIVE)?;
    let p = Package::open(&bytes).map_err(fail)?;
    match command {
        "package-verify" => writeln!(
            out,
            "valid gmdx:1 ({} entries, SHA-256 consistency only)",
            p.entries().len()
        ),
        "package-inspect" => {
            writeln!(out, "profile=gmdx:1\nentries={}", p.entries().len())
                .map_err(|_| "output failed")?;
            for entry in p.entries() {
                writeln!(out, "{} {} {}", entry.sha256, entry.size, entry.name)
                    .map_err(|_| "output failed")?;
            }
            Ok(())
        }
        "package-get" => {
            let name = args[2].to_str().ok_or("entry name must be UTF-8")?;
            out.write_all(p.get(name).map_err(fail)?)
        }
        "package-render" => out.write_all(p.render_html().map_err(|e| e.to_string())?.as_bytes()),
        _ => Err(io::Error::other("unknown command")),
    }
    .map_err(|_| "output failed".into())
}
fn write_snapshot(
    out: &mut impl Write,
    snapshot: &goreemark::reactive::Snapshot,
) -> Result<(), String> {
    for (i, v) in snapshot.outputs.iter().enumerate() {
        writeln!(out, "{}: {:?}", i + 1, v).map_err(|_| "output failed")?;
    }
    Ok(())
}
fn reactive_command(args: &[std::ffi::OsString]) -> Result<(), String> {
    let interactive = args[0] == "react-session";
    if args.len() < 3
        || args.len() > 3 + goreemark::reactive::MAX_INPUTS
        || (interactive && args.len() != 3)
    {
        return Err(
            "usage: goreemark react FILE FORM [NAME=VALUE ...]; goreemark react-session FILE FORM"
                .into(),
        );
    }
    let index = args[2]
        .to_str()
        .and_then(|s| s.parse::<usize>().ok())
        .and_then(|i| i.checked_sub(1))
        .ok_or("FORM must be a one-based form index")?;
    let data = read_bounded(Path::new(&args[1]), MAX_SOURCE)?;
    let doc = Document::parse(&data).map_err(|e| e.to_string())?;
    let form = doc
        .visuals()
        .iter()
        .filter_map(|v| match &v.value {
            goreemark::visual::Visual::Form(form) => Some(form),
            _ => None,
        })
        .nth(index)
        .ok_or("form not found")?;
    let mut session = form.session();
    let mut out = io::stdout().lock();
    if !interactive {
        let updates = args[3..]
            .iter()
            .map(|arg| {
                arg.to_str()
                    .and_then(|s| s.split_once('='))
                    .ok_or("expected NAME=VALUE")
            })
            .collect::<Result<Vec<_>, _>>()?;
        session.apply_text(&updates).map_err(|e| e.to_string())?;
        return write_snapshot(&mut out, session.snapshot());
    }
    use std::io::BufRead;
    let mut input = io::stdin().lock();
    write_snapshot(&mut out, session.snapshot())?;
    out.flush().map_err(|_| "output failed")?;
    loop {
        let mut line = Vec::new();
        let count = (&mut input)
            .take(1025)
            .read_until(b'\n', &mut line)
            .map_err(|_| "input failed")?;
        if count == 0 {
            return Ok(());
        }
        if count > 1024 {
            return Err("session command exceeds byte limit".into());
        }
        let line = std::str::from_utf8(&line).map_err(|_| "session command must be UTF-8")?;
        let line = line.strip_suffix('\n').unwrap_or(line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let result = match line {
            "quit" => return Ok(()),
            "show" => Ok(()),
            "reset" => {
                session.reset();
                Ok(())
            }
            _ => {
                if let Some((name, value)) =
                    line.strip_prefix("set ").and_then(|s| s.split_once('='))
                {
                    session
                        .apply_text(&[(name, value)])
                        .map(|_| ())
                        .map_err(|e| e.to_string())
                } else {
                    Err("expected set NAME=VALUE, show, reset or quit".into())
                }
            }
        };
        match result {
            Ok(()) => write_snapshot(&mut out, session.snapshot())?,
            Err(e) => writeln!(out, "error: {e}").map_err(|_| "output failed")?,
        }
        out.flush().map_err(|_| "output failed")?;
    }
}

fn authenticated_command(args: &[std::ffi::OsString]) -> Result<(), String> {
    use goreemark::authentication::{
        AuthenticatedPackage, TrustedKey, MAX_PUBLIC_KEY, MAX_SIGNATURE,
    };
    let command = args[0].to_str().ok_or("invalid command")?;
    let count = if command == "package-auth-get" { 5 } else { 4 };
    if args.len() != count {
        return Err("usage: goreemark package-auth-verify|package-auth-render FILE SIGNATURE TRUSTED_PUBLIC_KEY; package-auth-get FILE SIGNATURE TRUSTED_PUBLIC_KEY ENTRY".into());
    }
    let archive = read_bounded(Path::new(&args[1]), package::MAX_ARCHIVE)?;
    let signature = read_bounded(Path::new(&args[2]), MAX_SIGNATURE)?;
    let public = read_bounded(Path::new(&args[3]), MAX_PUBLIC_KEY)?;
    let trusted = TrustedKey::parse(&public).map_err(|e| e.to_string())?;
    let verified =
        AuthenticatedPackage::open(&archive, &signature, &trusted).map_err(|e| e.to_string())?;
    let mut out = io::stdout().lock();
    match command {
        "package-auth-verify" => writeln!(
            out,
            "authenticated gmdx:1 (signer {})",
            verified.signer_fingerprint()
        ),
        "package-auth-render" => out.write_all(
            verified
                .package()
                .render_html()
                .map_err(|e| e.to_string())?
                .as_bytes(),
        ),
        "package-auth-get" => out.write_all(
            verified
                .package()
                .get(args[4].to_str().ok_or("invalid entry name")?)
                .map_err(|e| e.to_string())?,
        ),
        _ => return Err("unknown authentication command".into()),
    }
    .map_err(|_| "output failed".into())
}
fn decrypt_file(
    ciphertext_path: &Path,
    identity_path: &Path,
) -> Result<zeroize::Zeroizing<Vec<u8>>, String> {
    let identity = read_identity(identity_path)?;
    use goreemark::confidential;
    let ciphertext = read_bounded(ciphertext_path, confidential::MAX_CIPHERTEXT)?;
    confidential::decrypt(&ciphertext, &identity).map_err(|e| e.to_string())
}
fn read_identity(path: &Path) -> Result<goreemark::confidential::Identity, String> {
    use goreemark::confidential::{self, Identity};
    use zeroize::Zeroizing;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = std::fs::symlink_metadata(path).map_err(|_| "cannot inspect identity file")?;
        if !meta.is_file() || meta.permissions().mode() & 0o077 != 0 {
            return Err(
                "identity must be a private regular file (no group/other permissions)".into(),
            );
        }
    }
    let secret = Zeroizing::new(read_bounded(path, confidential::MAX_IDENTITY_FILE)?);
    let identity = Identity::parse(&secret).map_err(|e| e.to_string())?;
    drop(secret);
    Ok(identity)
}
fn confidential_command(args: &[std::ffi::OsString]) -> Result<(), String> {
    use goreemark::confidential;
    use zeroize::Zeroizing;
    let command = args[0].to_str().ok_or("invalid command")?;
    let mut out = io::stdout().lock();
    if command == "package-encrypt" {
        if !(3..=2 + confidential::MAX_RECIPIENTS).contains(&args.len()) {
            return Err("usage: goreemark package-encrypt FILE RECIPIENT [RECIPIENT ...]".into());
        }
        let bytes = Zeroizing::new(read_bounded(Path::new(&args[1]), package::MAX_ARCHIVE)?);
        let recipients = args[2..]
            .iter()
            .map(|a| a.to_str().ok_or("invalid recipient"))
            .collect::<Result<Vec<_>, _>>()?;
        let encrypted = confidential::encrypt(&bytes, &recipients).map_err(|e| e.to_string())?;
        return out
            .write_all(&encrypted)
            .map_err(|_| "output failed".into());
    }
    let expected = match command {
        "package-decrypt-get" => 4,
        "package-decrypt-auth-render" => 5,
        _ => 3,
    };
    if args.len() != expected {
        return Err("usage: goreemark package-decrypt|package-decrypt-render FILE IDENTITY; package-decrypt-get FILE IDENTITY ENTRY; package-decrypt-auth-render FILE IDENTITY SIGNATURE TRUSTED_PUBLIC_KEY".into());
    }
    let plaintext = decrypt_file(Path::new(&args[1]), Path::new(&args[2]))?;
    match command {
        "package-decrypt" => out.write_all(&plaintext),
        "package-decrypt-auth-render" => {
            use goreemark::authentication::{
                AuthenticatedPackage, TrustedKey, MAX_PUBLIC_KEY, MAX_SIGNATURE,
            };
            let sig = read_bounded(Path::new(&args[3]), MAX_SIGNATURE)?;
            let public = read_bounded(Path::new(&args[4]), MAX_PUBLIC_KEY)?;
            let trusted = TrustedKey::parse(&public).map_err(|e| e.to_string())?;
            let p = AuthenticatedPackage::open(&plaintext, &sig, &trusted)
                .map_err(|e| e.to_string())?;
            out.write_all(
                p.package()
                    .render_html()
                    .map_err(|e| e.to_string())?
                    .as_bytes(),
            )
        }
        "package-decrypt-render" | "package-decrypt-get" => {
            let p = Package::open(&plaintext).map_err(|e| e.to_string())?;
            if command == "package-decrypt-get" {
                out.write_all(
                    p.get(args[3].to_str().ok_or("invalid entry name")?)
                        .map_err(|e| e.to_string())?,
                )
            } else {
                out.write_all(p.render_html().map_err(|e| e.to_string())?.as_bytes())
            }
        }
        _ => return Err("unknown confidentiality command".into()),
    }
    .map_err(|_| "output failed".into())
}
fn host_command(args: &[std::ffi::OsString]) -> Result<(), String> {
    use goreemark::host::{Host, MAX_REQUEST, MAX_RESPONSE};
    use std::io::BufRead;
    if args.len() != 3 {
        return Err("usage: goreemark form-host FILE FORM".into());
    }
    let index = args[2]
        .to_str()
        .and_then(|s| s.parse::<usize>().ok())
        .and_then(|i| i.checked_sub(1))
        .ok_or("invalid form index")?;
    let bytes = read_bounded(Path::new(&args[1]), MAX_SOURCE)?;
    let doc = Document::parse(&bytes).map_err(|e| e.to_string())?;
    let form = doc
        .visuals()
        .iter()
        .filter_map(|v| match &v.value {
            goreemark::visual::Visual::Form(f) => Some(f),
            _ => None,
        })
        .nth(index)
        .ok_or("form not found")?;
    let mut host = Host::new(form);
    let mut out = io::stdout().lock();
    let mut input = io::stdin().lock();
    fn emit(out: &mut impl Write, value: &serde_json::Value) -> Result<(), String> {
        let bytes = serde_json::to_vec(value).map_err(|_| "serialization failed")?;
        if bytes.len() + 1 > MAX_RESPONSE {
            return Err("response exceeds limit".into());
        }
        out.write_all(&bytes)
            .and_then(|_| out.write_all(b"\n"))
            .and_then(|_| out.flush())
            .map_err(|_| "output failed".into())
    }
    emit(&mut out, &host.initial())?;
    loop {
        let mut line = Vec::new();
        let count = (&mut input)
            .take((MAX_REQUEST + 1) as u64)
            .read_until(b'\n', &mut line)
            .map_err(|_| "input failed")?;
        if count == 0 {
            return Ok(());
        }
        if count > MAX_REQUEST {
            return Err("request exceeds byte limit".into());
        }
        if line.last() != Some(&b'\n') {
            return Err("incomplete request".into());
        }
        match host.request(&line) {
            Some(reply) => emit(&mut out, &reply)?,
            None => return Ok(()),
        }
    }
}

fn viewer_command(args: &[std::ffi::OsString]) -> Result<(), String> {
    use goreemark::{
        authentication::{AuthenticatedPackage, TrustedKey, MAX_PUBLIC_KEY, MAX_SIGNATURE},
        host::MAX_REQUEST,
        viewer::{Viewer, MAX_MODEL},
    };
    use std::io::BufRead;
    let mode = args
        .first()
        .and_then(|x| x.to_str())
        .ok_or("invalid viewer mode")?;
    let expected = match mode {
        "viewer-host" | "viewer-package-host" => 2,
        "viewer-auth-host" => 4,
        "viewer-decrypt-host" => 3,
        "viewer-decrypt-auth-host" => 5,
        _ => return Err("invalid viewer mode".into()),
    };
    if args.len() != expected {
        return Err("invalid viewer arguments; see --help".into());
    }
    let encrypted = matches!(mode, "viewer-decrypt-host" | "viewer-decrypt-auth-host");
    let bytes = if encrypted {
        decrypt_file(Path::new(&args[1]), Path::new(&args[2]))?
    } else {
        zeroize::Zeroizing::new(read_bounded(
            Path::new(&args[1]),
            if mode == "viewer-host" {
                MAX_SOURCE
            } else {
                package::MAX_ARCHIVE
            },
        )?)
    };
    let unsigned;
    let signed;
    let (package, trust) = match mode {
        "viewer-host" => (None, "Local source (not authenticated)".to_owned()),
        "viewer-package-host" | "viewer-decrypt-host" => {
            unsigned = Package::open(&bytes).map_err(|e| e.to_string())?;
            (
                Some(&unsigned),
                if encrypted {
                    "Decrypted package (sender not authenticated)"
                } else {
                    "Package integrity only (not authenticated)"
                }
                .to_owned(),
            )
        }
        "viewer-auth-host" | "viewer-decrypt-auth-host" => {
            let offset = usize::from(encrypted);
            let sig = read_bounded(Path::new(&args[2 + offset]), MAX_SIGNATURE)?;
            let public = read_bounded(Path::new(&args[3 + offset]), MAX_PUBLIC_KEY)?;
            let key = TrustedKey::parse(&public).map_err(|e| e.to_string())?;
            signed = AuthenticatedPackage::open(&bytes, &sig, &key).map_err(|e| e.to_string())?;
            (
                Some(signed.package()),
                format!(
                    "{}Authenticated signer {}",
                    if encrypted {
                        "Decrypted package · "
                    } else {
                        ""
                    },
                    signed.signer_fingerprint()
                ),
            )
        }
        _ => return Err("invalid viewer mode".into()),
    };
    let doc = Document::parse(package.map_or(bytes.as_slice(), Package::document))
        .map_err(|e| e.to_string())?;
    let mut viewer = Viewer::new(&doc, package).map_err(|e| e.to_string())?;
    let mut first = viewer.initial();
    first["trust"] = serde_json::json!(trust);
    let mut out = io::stdout().lock();
    let mut input = io::stdin().lock();
    fn emit(out: &mut impl Write, value: &serde_json::Value) -> Result<(), String> {
        let bytes = serde_json::to_vec(value).map_err(|_| "serialization failed")?;
        if bytes.len() + 1 > MAX_MODEL {
            return Err("viewer response exceeds limit".into());
        }
        out.write_all(&bytes)
            .and_then(|_| out.write_all(b"\n"))
            .and_then(|_| out.flush())
            .map_err(|_| "output failed".into())
    }
    emit(&mut out, &first)?;
    loop {
        let mut line = Vec::new();
        let count = (&mut input)
            .take((MAX_REQUEST + 1) as u64)
            .read_until(b'\n', &mut line)
            .map_err(|_| "input failed")?;
        if count == 0 {
            return Ok(());
        }
        if count > MAX_REQUEST || line.last() != Some(&b'\n') {
            return Err("invalid request length or framing".into());
        }
        match viewer.request(&line) {
            Some(r) => emit(&mut out, &r)?,
            None => return Ok(()),
        }
    }
}

fn new_id() -> Result<String, String> {
    let mut random = [0u8; 16];
    getrandom::fill(&mut random).map_err(|_| "secure randomness unavailable")?;
    Ok(goreemark::identity::from_random(random))
}
fn adoption_command(args: &[std::ffi::OsString]) -> Result<(), String> {
    use goreemark::{
        editor, identity, migration,
        sdk::{self, PreviewInput},
    };
    let command = args[0].to_str().ok_or("invalid command")?;
    let expected = if command == "edit-candidate" { 4 } else { 2 };
    if args.len() != expected {
        return Err("invalid adoption arguments; see --help".into());
    }
    let bytes = read_bounded(
        Path::new(&args[1]),
        if command == "preview-package" {
            package::MAX_ARCHIVE
        } else {
            MAX_SOURCE
        },
    )?;
    let result = match command {
        "import-markdown" => migration::import_markdown(&bytes)
            .map_err(|e| e.to_string())?
            .into_bytes(),
        "export-markdown" => migration::export_markdown(&bytes)
            .map_err(|e| e.to_string())?
            .to_vec(),
        "document-id" => {
            let id = identity::get(&bytes).map_err(|e| e.to_string())?;
            format!("{}\n", id.ok_or("document has no identity")?).into_bytes()
        }
        "document-id-assign" => identity::assign(&bytes, &new_id()?)
            .map_err(|e| e.to_string())?
            .into_bytes(),
        "document-id-renew" => identity::renew(&bytes, &new_id()?)
            .map_err(|e| e.to_string())?
            .into_bytes(),
        "document-id-remove" => identity::remove(&bytes)
            .map_err(|e| e.to_string())?
            .into_bytes(),
        "edit-revision" => {
            Document::parse(&bytes).map_err(|e| e.to_string())?;
            format!("{}\n", editor::revision(&bytes)).into_bytes()
        }
        "edit-candidate" => {
            let expected = args[2].to_str().ok_or("invalid revision")?;
            let candidate = read_bounded(Path::new(&args[3]), MAX_SOURCE)?;
            editor::prepare(&bytes, expected, &candidate)
                .map_err(|e| e.to_string())?
                .into_bytes()
        }
        "preview-source" | "preview-package" => {
            let input = if command == "preview-source" {
                PreviewInput::Source(&bytes)
            } else {
                PreviewInput::Package(&bytes)
            };
            sdk::preview(input)
                .and_then(|p| p.into_json())
                .map_err(|e| e.to_string())?
        }
        _ => return Err("invalid adoption command".into()),
    };
    io::stdout()
        .lock()
        .write_all(&result)
        .map_err(|_| "output failed".into())
}
#[cfg(target_os = "linux")]
fn read_proof(
    signature: &std::ffi::OsStr,
    key: &std::ffi::OsStr,
) -> Result<goreemark::editor_io::RevisionSignature, String> {
    use goreemark::authentication::{TrustedKey, MAX_PUBLIC_KEY, MAX_SIGNATURE};
    Ok(goreemark::editor_io::RevisionSignature {
        signature: read_bounded(Path::new(signature), MAX_SIGNATURE)?,
        trusted: TrustedKey::parse(&read_bounded(Path::new(key), MAX_PUBLIC_KEY)?)
            .map_err(|e| e.to_string())?,
    })
}
#[cfg(target_os = "linux")]
fn read_draft(limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    io::stdin()
        .lock()
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "cannot read draft")?;
    if bytes.len() > limit {
        return Err("draft exceeds limit".into());
    }
    Ok(bytes)
}
#[cfg(target_os = "linux")]
fn editor_command(args: &[std::ffi::OsString]) -> Result<(), String> {
    use goreemark::{editor_io, file_save, viewer::MAX_MODEL};
    let op = args[0].to_str().ok_or("invalid editor operation")?;
    let expected = match op {
        "editor-new" | "editor-new-preview" => 1,
        "editor-new-save" => 2,
        "editor-open" | "editor-read-save-receipt" => 2,
        "editor-check" => 4,
        "editor-save-copy" => 5,
        "editor-begin" | "editor-earlier-list" | "editor-earlier-clear" => 3,
        "editor-compare-file" => 2,
        "editor-earlier-open" => 4,
        "editor-earlier-copy" => 5,
        "editor-finish-save" => 6,
        "editor-save" => 8,
        "editor-replace-local-with-receipt" => 5,
        "editor-recover-stage-copy" => 6,
        "editor-inspect-interrupted-save" if (5..=6).contains(&args.len()) => args.len(),
        "editor-preview" => 3,
        "editor-identity-copy" => 5,
        "editor-save-as" | "editor-replace-local" => 4,
        "editor-checkpoint" => 3,
        "editor-recover" => 2,
        "editor-checkpoint-encrypted" if (4..=11).contains(&args.len()) => args.len(),
        "editor-recover-encrypted" => 3,
        "editor-revision-snapshot" | "editor-revision-restore" => 4,
        "editor-revision-inspect" | "editor-catalog-inspect" => 2,
        "editor-catalog-verify" | "editor-catalog-states" => 3,
        "editor-catalog-create-encrypted" if (5..=36).contains(&args.len()) => args.len(),
        "editor-catalog-inspect-encrypted" => 3,
        "editor-catalog-verify-encrypted" | "editor-catalog-states-encrypted" => 5,
        "editor-catalog-create" if (3..=34).contains(&args.len()) => args.len(),
        "editor-revision-snapshot-encrypted" if (5..=12).contains(&args.len()) => args.len(),
        "editor-revision-inspect-encrypted" => 3,
        "editor-revision-inspect-signed" => 4,
        "editor-revision-verify-history"
            if (4..=97).contains(&args.len()) && args.len() % 3 == 1 =>
        {
            args.len()
        }
        "editor-revision-diff-encrypted" | "editor-revision-restore-plaintext" => 5,
        "editor-revision-compare" | "editor-revision-diff" => 3,
        _ => return Err("unknown editor operation".into()),
    };
    if args.len() != expected {
        return Err("invalid editor arguments".into());
    }
    // The two commands for an unsaved new document have no path.
    let path = args.get(1).map_or(Path::new(""), Path::new);
    let reply = if op == "editor-new" {
        editor_io::new_document()?
    } else if op == "editor-new-preview" || op == "editor-new-save" {
        let mut candidate = Vec::new();
        io::stdin()
            .lock()
            .take((MAX_SOURCE + 1) as u64)
            .read_to_end(&mut candidate)
            .map_err(|_| "cannot read draft")?;
        if candidate.len() > MAX_SOURCE {
            return Err("draft exceeds limit".into());
        }
        if op == "editor-new-preview" {
            editor_io::validate_new(&candidate)?
        } else {
            editor_io::save_new(&candidate, path)?
        }
    } else if op == "editor-check" || op == "editor-save-copy" || op == "editor-save" {
        let at = if op == "editor-save" { 2 } else { 1 };
        let length: usize = args[at + 2]
            .to_str()
            .and_then(|s| s.parse().ok())
            .filter(|n| *n <= MAX_SOURCE)
            .ok_or("invalid length")?;
        // The text that the person started from, then the draft.
        let input = read_draft(length + MAX_SOURCE)?;
        let (text, draft) = input.split_at_checked(length).ok_or("incomplete input")?;
        let base = file_save::Base {
            revision: args[at].to_str().ok_or("invalid revision")?,
            crlf: match args[at + 1].to_str() {
                Some("LF") => false,
                Some("CRLF") => true,
                _ => return Err("invalid line ending".into()),
            },
            text,
        };
        if op == "editor-check" {
            file_save::check(&base, draft)?
        } else if op == "editor-save-copy" {
            file_save::save_copy(&base, draft, Path::new(&args[4]))?
        } else {
            let request = file_save::Request {
                path,
                store: Path::new(&args[7]),
                base,
                over: args[5].to_str().ok_or("invalid revision")?,
                keep: match args[6].to_str() {
                    Some("keep") => true,
                    Some("forget") => false,
                    _ => return Err("invalid choice".into()),
                },
            };
            file_save::save(&request, draft)?
        }
    } else if op == "editor-begin" {
        file_save::begin(path, Path::new(&args[2]))?
    } else if op == "editor-finish-save" {
        file_save::finish(
            path,
            Path::new(&args[2]),
            match args[3].to_str() {
                Some("newer") => true,
                Some("file") => false,
                _ => return Err("invalid choice".into()),
            },
            args[4].to_str().ok_or("invalid revision")?,
            args[5].to_str().ok_or("invalid revision")?,
        )?
    } else if op == "editor-compare-file" {
        file_save::compare_file(path, &read_draft(MAX_SOURCE)?)?
    } else if op == "editor-earlier-list" {
        file_save::list_earlier(path, Path::new(&args[2]), &read_draft(MAX_SOURCE)?)?
    } else if op == "editor-earlier-open" {
        file_save::open_earlier(
            path,
            Path::new(&args[2]),
            args[3].to_str().ok_or("invalid earlier text")?,
            &read_draft(MAX_SOURCE)?,
        )?
    } else if op == "editor-earlier-copy" {
        file_save::copy_earlier(
            path,
            Path::new(&args[2]),
            args[3].to_str().ok_or("invalid earlier text")?,
            Path::new(&args[4]),
        )?
    } else if op == "editor-earlier-clear" {
        file_save::clear_earlier(path, Path::new(&args[2]))?
    } else if op == "editor-catalog-create-encrypted" {
        editor_io::create_encrypted_catalog(
            path,
            &args[4..].iter().map(Path::new).collect::<Vec<_>>(),
            &read_identity(Path::new(&args[2]))?,
            args[3].to_str().ok_or("invalid recipient")?,
        )?
    } else if op == "editor-catalog-inspect-encrypted" {
        editor_io::inspect_encrypted_catalog(path, &read_identity(Path::new(&args[2]))?)?
    } else if op == "editor-catalog-verify-encrypted" {
        editor_io::verify_encrypted_catalog(
            path,
            args[2].to_str().ok_or("invalid catalog digest")?,
            &read_identity(Path::new(&args[3]))?,
            &read_identity(Path::new(&args[4]))?,
        )?
    } else if op == "editor-catalog-states-encrypted" {
        editor_io::encrypted_catalog_states(
            path,
            args[2].to_str().ok_or("invalid catalog digest")?,
            &read_identity(Path::new(&args[3]))?,
            &read_identity(Path::new(&args[4]))?,
        )?
    } else if op == "editor-catalog-states" {
        editor_io::revision_catalog_states(path, args[2].to_str().ok_or("invalid catalog digest")?)?
    } else if op == "editor-catalog-create" {
        editor_io::create_revision_catalog(
            path,
            &args[2..].iter().map(Path::new).collect::<Vec<_>>(),
        )?
    } else if op == "editor-catalog-inspect" {
        editor_io::inspect_revision_catalog(path)?
    } else if op == "editor-catalog-verify" {
        editor_io::verify_revision_catalog(path, args[2].to_str().ok_or("invalid catalog digest")?)?
    } else if op == "editor-recover-stage-copy" {
        editor_io::recover_stage_copy(
            path,
            args[2].to_str().ok_or("invalid receipt digest")?,
            Path::new(&args[3]),
            Path::new(&args[4]),
            Path::new(&args[5]),
        )?
    } else if op == "editor-read-save-receipt" {
        editor_io::read_transaction_receipt(path)?
    } else if op == "editor-inspect-interrupted-save" {
        editor_io::inspect_interrupted_save(
            path,
            args[2].to_str().ok_or("invalid original revision")?,
            args[3].to_str().ok_or("invalid candidate revision")?,
            Path::new(&args[4]),
            args.get(5).map(Path::new),
        )?
    } else if op == "editor-identity-copy" {
        use goreemark::identity;
        let change = args[4].to_str().ok_or("invalid identity change")?;
        let id = if change == "remove" {
            String::new()
        } else {
            new_id()?
        };
        editor_io::identity_copy(
            path,
            args[2].to_str().ok_or("invalid revision")?,
            Path::new(&args[3]),
            |bytes| match change {
                "assign" => identity::assign(bytes, &id),
                "renew" => identity::renew(bytes, &id),
                "remove" => identity::remove(bytes),
                _ => Err(identity::IdentityError::Format),
            },
        )?
    } else if op == "editor-revision-inspect-signed" {
        editor_io::inspect_revision_signed(path, &read_proof(&args[2], &args[3])?)?
    } else if op == "editor-revision-verify-history" {
        let records = args[1..]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|[record, signature, key]| Ok((Path::new(record), read_proof(signature, key)?)))
            .collect::<Result<Vec<_>, String>>()?;
        editor_io::verify_signed_history(&records)?
    } else if op == "editor-revision-inspect-encrypted" {
        editor_io::inspect_revision_encrypted(path, &read_identity(Path::new(&args[2]))?)?
    } else if op == "editor-revision-diff-encrypted" {
        editor_io::diff_revisions_encrypted(
            path,
            &read_identity(Path::new(&args[2]))?,
            Path::new(&args[3]),
            &read_identity(Path::new(&args[4]))?,
        )?
    } else if op == "editor-revision-restore-plaintext" {
        editor_io::restore_revision_plaintext(
            path,
            &read_identity(Path::new(&args[2]))?,
            args[3].to_str().ok_or("invalid revision")?,
            Path::new(&args[4]),
        )?
    } else if op == "editor-revision-snapshot-encrypted" {
        let mut draft = zeroize::Zeroizing::new(Vec::new());
        io::stdin()
            .lock()
            .take((MAX_SOURCE + 1) as u64)
            .read_to_end(&mut draft)
            .map_err(|_| "cannot read draft")?;
        if draft.len() > MAX_SOURCE {
            return Err("draft exceeds limit".into());
        }
        let recipients = args[4..]
            .iter()
            .map(|a| a.to_str().ok_or("invalid recipient"))
            .collect::<Result<Vec<_>, _>>()?;
        editor_io::snapshot_revision_encrypted(
            path,
            args[2].to_str().ok_or("invalid revision")?,
            &draft,
            Path::new(&args[3]),
            &recipients,
        )?
    } else if op == "editor-revision-inspect" {
        editor_io::inspect_revision(path)?
    } else if op == "editor-revision-diff" {
        editor_io::visual_diff(path, Path::new(&args[2]))?
    } else if op == "editor-revision-compare" {
        editor_io::compare_revisions(path, Path::new(&args[2]))?
    } else if op == "editor-revision-restore" {
        editor_io::restore_revision(
            path,
            args[2].to_str().ok_or("invalid revision")?,
            Path::new(&args[3]),
        )?
    } else if op == "editor-revision-snapshot" {
        let mut draft = Vec::new();
        io::stdin()
            .lock()
            .take((MAX_SOURCE + 1) as u64)
            .read_to_end(&mut draft)
            .map_err(|_| "cannot read draft")?;
        if draft.len() > MAX_SOURCE {
            return Err("draft exceeds limit".into());
        }
        editor_io::snapshot_revision(
            path,
            args[2].to_str().ok_or("invalid revision")?,
            &draft,
            Path::new(&args[3]),
        )?
    } else if op == "editor-recover" {
        editor_io::recover(path)?
    } else if op == "editor-recover-encrypted" {
        editor_io::recover_encrypted(path, &read_identity(Path::new(&args[2]))?)?
    } else if op == "editor-checkpoint" || op == "editor-checkpoint-encrypted" {
        let rev = args[1].to_str().ok_or("invalid revision")?;
        let mut draft = zeroize::Zeroizing::new(Vec::new());
        io::stdin()
            .lock()
            .take((MAX_SOURCE + 1) as u64)
            .read_to_end(&mut draft)
            .map_err(|_| "cannot read draft")?;
        if op == "editor-checkpoint-encrypted" {
            let recipients = args[3..]
                .iter()
                .map(|a| a.to_str().ok_or("invalid recipient"))
                .collect::<Result<Vec<_>, _>>()?;
            editor_io::checkpoint_encrypted(rev, &draft, Path::new(&args[2]), &recipients)?;
        } else {
            editor_io::checkpoint(rev, &draft, Path::new(&args[2]))?;
        }
        serde_json::json!({"version":1,"saved":true})
    } else {
        let original = editor_io::read(path)?;
        if op == "editor-open" {
            editor_io::open(&original)?
        } else {
            let revision = args[2].to_str().ok_or("invalid revision")?;
            let mut candidate = Vec::new();
            io::stdin()
                .lock()
                .take((MAX_SOURCE + 1) as u64)
                .read_to_end(&mut candidate)
                .map_err(|_| "cannot read draft")?;
            if candidate.len() > MAX_SOURCE {
                return Err("draft exceeds limit".into());
            }
            if op == "editor-preview" {
                editor_io::validate(&original, revision, &candidate)?
            } else if op == "editor-replace-local-with-receipt" {
                editor_io::replace_local_with_receipt(
                    path,
                    revision,
                    &candidate,
                    Path::new(&args[3]),
                    Path::new(&args[4]),
                )?
            } else if op == "editor-replace-local" {
                editor_io::replace_local(path, revision, &candidate, Path::new(&args[3]))?
            } else {
                editor_io::save_as(path, revision, &candidate, Path::new(&args[3]))?
            }
        }
    };
    let data = serde_json::to_vec(&reply).map_err(|_| "cannot encode editor response")?;
    if data.len() > MAX_MODEL + 2 * 1024 * 1024 {
        return Err("editor response exceeds limit".into());
    }
    io::stdout()
        .lock()
        .write_all(&data)
        .map_err(|_| "output failed".into())
}
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    #[cfg(target_os = "linux")]
    if args.first().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s,
            "editor-new"
                | "editor-new-preview"
                | "editor-new-save"
                | "editor-open"
                | "editor-begin"
                | "editor-check"
                | "editor-save-copy"
                | "editor-save"
                | "editor-finish-save"
                | "editor-compare-file"
                | "editor-earlier-list"
                | "editor-earlier-open"
                | "editor-earlier-copy"
                | "editor-earlier-clear"
                | "editor-preview"
                | "editor-identity-copy"
                | "editor-save-as"
                | "editor-replace-local"
                | "editor-replace-local-with-receipt"
                | "editor-read-save-receipt"
                | "editor-recover-stage-copy"
                | "editor-inspect-interrupted-save"
                | "editor-checkpoint"
                | "editor-recover"
                | "editor-checkpoint-encrypted"
                | "editor-recover-encrypted"
                | "editor-revision-snapshot"
                | "editor-revision-inspect"
                | "editor-catalog-create"
                | "editor-catalog-inspect"
                | "editor-catalog-verify"
                | "editor-catalog-states"
                | "editor-catalog-states-encrypted"
                | "editor-catalog-create-encrypted"
                | "editor-catalog-inspect-encrypted"
                | "editor-catalog-verify-encrypted"
                | "editor-revision-compare"
                | "editor-revision-diff"
                | "editor-revision-restore"
                | "editor-revision-snapshot-encrypted"
                | "editor-revision-inspect-encrypted"
                | "editor-revision-inspect-signed"
                | "editor-revision-verify-history"
                | "editor-revision-diff-encrypted"
                | "editor-revision-restore-plaintext"
        )
    }) {
        return editor_command(&args);
    }
    if args.first().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s,
            "import-markdown"
                | "export-markdown"
                | "edit-revision"
                | "edit-candidate"
                | "document-id"
                | "document-id-assign"
                | "document-id-renew"
                | "document-id-remove"
                | "preview-source"
                | "preview-package"
        )
    }) {
        return adoption_command(&args);
    }
    if args.first().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s,
            "viewer-host"
                | "viewer-package-host"
                | "viewer-auth-host"
                | "viewer-decrypt-host"
                | "viewer-decrypt-auth-host"
        )
    }) {
        return viewer_command(&args);
    }
    if args.first().is_some_and(|s| s == "form-host") {
        return host_command(&args);
    }
    if args.first().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s,
            "package-encrypt"
                | "package-decrypt"
                | "package-decrypt-render"
                | "package-decrypt-get"
                | "package-decrypt-auth-render"
        )
    }) {
        return confidential_command(&args);
    }
    if args.first().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s,
            "package-auth-verify" | "package-auth-render" | "package-auth-get"
        )
    }) {
        return authenticated_command(&args);
    }
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("goreemark <validate|inspect|render|source|structure> FILE\nOutput is stdout only. render emits inert HTML. source preserves exact UTF-8 bytes.\ngoreemark pack DOCUMENT [NAME=FILE ...]\ngoreemark <package-verify|package-inspect|package-render> FILE\ngoreemark package-get FILE ENTRY\nPackages are validated before stdout; only explicit admitted PNG references render.\ngoreemark package-auth-verify|package-auth-render FILE SIGNATURE TRUSTED_PUBLIC_KEY\ngoreemark package-auth-get FILE SIGNATURE TRUSTED_PUBLIC_KEY ENTRY\ngoreemark package-encrypt FILE RECIPIENT [RECIPIENT ...]\ngoreemark package-decrypt|package-decrypt-render FILE IDENTITY\ngoreemark package-decrypt-get FILE IDENTITY ENTRY\ngoreemark package-decrypt-auth-render FILE IDENTITY SIGNATURE TRUSTED_PUBLIC_KEY\ngoreemark react FILE FORM [NAME=VALUE ...]\ngoreemark react-session FILE FORM (stdin: set NAME=VALUE, show, reset, quit)\ngoreemark form-host FILE FORM (versioned JSON lines over stdin/stdout)\ngoreemark viewer-host FILE | viewer-package-host FILE | viewer-auth-host FILE SIGNATURE TRUSTED_PUBLIC_KEY\nviewer-decrypt-host FILE IDENTITY | viewer-decrypt-auth-host FILE IDENTITY SIGNATURE TRUSTED_PUBLIC_KEY\ngoreemark import-markdown|export-markdown|edit-revision FILE\ngoreemark edit-candidate ORIGINAL EXPECTED_SHA256 CANDIDATE\ngoreemark document-id|document-id-assign|document-id-renew|document-id-remove FILE (candidate to stdout; never writes)\ngoreemark preview-source|preview-package FILE");
        #[cfg(target_os = "linux")]
        println!("goreemark editor-open ABSOLUTE_FILE\ngoreemark editor-begin ABSOLUTE_GMD ABSOLUTE_STORE\ngoreemark editor-check BASE_SHA256 LF|CRLF BASE_BYTES (base text, then draft via stdin)\ngoreemark editor-save-copy BASE_SHA256 LF|CRLF BASE_BYTES NEW_ABSOLUTE_GMD (base text, then draft via stdin)\ngoreemark editor-save ABSOLUTE_GMD BASE_SHA256 LF|CRLF BASE_BYTES REPLACED_SHA256 keep|forget ABSOLUTE_STORE (base text, then draft via stdin)\ngoreemark editor-finish-save ABSOLUTE_GMD ABSOLUTE_STORE newer|file CURRENT_SHA256 NEWER_SHA256\ngoreemark editor-compare-file ABSOLUTE_GMD (draft via stdin)\ngoreemark editor-earlier-list ABSOLUTE_GMD ABSOLUTE_STORE (draft via stdin)\ngoreemark editor-earlier-open ABSOLUTE_GMD ABSOLUTE_STORE ID (draft via stdin)\ngoreemark editor-earlier-copy ABSOLUTE_GMD ABSOLUTE_STORE ID NEW_ABSOLUTE_GMD\ngoreemark editor-earlier-clear ABSOLUTE_GMD ABSOLUTE_STORE\ngoreemark editor-preview ABSOLUTE_FILE EXPECTED_SHA256 (draft via stdin)\ngoreemark editor-save-as ABSOLUTE_FILE EXPECTED_SHA256 NEW_ABSOLUTE_GMD (draft via stdin)\ngoreemark editor-identity-copy ABSOLUTE_FILE EXPECTED_SHA256 NEW_ABSOLUTE_GMD assign|renew|remove\ngoreemark editor-replace-local ABSOLUTE_FILE EXPECTED_SHA256 NEW_SAME_DIRECTORY_BACKUP_GMD (draft via stdin; private cooperating writers only)\ngoreemark editor-replace-local-with-receipt SOURCE OLD_SHA256 NEW_BACKUP NEW_RECEIPT_GMDTXN (draft via stdin)\ngoreemark editor-read-save-receipt ABSOLUTE_GMDTXN\ngoreemark editor-recover-stage-copy RECEIPT EXPECTED_RECORD_SHA256 ORIGINAL_OR_BACKUP STAGE NEW_GMD (explicit plaintext copy)\ngoreemark editor-inspect-interrupted-save ABSOLUTE_SOURCE OLD_SHA256 NEW_SHA256 ABSOLUTE_BACKUP [ABSOLUTE_STAGE]\ngoreemark editor-checkpoint EXPECTED_SHA256 NEW_ABSOLUTE_RECOVERY (draft via stdin)\ngoreemark editor-recover ABSOLUTE_RECOVERY\neditor-checkpoint-encrypted EXPECTED_SHA256 NEW_ABSOLUTE_RECOVERY_AGE RECIPIENT... (draft via stdin)\neditor-recover-encrypted ABSOLUTE_RECOVERY_AGE IDENTITY\ngoreemark editor-revision-snapshot ORIGINAL EXPECTED_SHA256 NEW_ABSOLUTE_GMDREV (draft via stdin)\ngoreemark editor-catalog-create NEW_GMDCAT ABSOLUTE_GMDREV...\ngoreemark editor-catalog-create-encrypted NEW_GMDCAT_AGE RECORD_IDENTITY CATALOG_RECIPIENT GMDREV_AGE...\ngoreemark editor-catalog-inspect-encrypted GMDCAT_AGE CATALOG_IDENTITY\ngoreemark editor-catalog-verify-encrypted GMDCAT_AGE EXPECTED_CATALOG_SHA256 CATALOG_IDENTITY RECORD_IDENTITY\ngoreemark editor-catalog-inspect ABSOLUTE_GMDCAT\ngoreemark editor-catalog-verify ABSOLUTE_GMDCAT EXPECTED_CATALOG_SHA256\ngoreemark editor-revision-inspect ABSOLUTE_GMDREV\ngoreemark editor-revision-inspect-signed GMDREV SIGNATURE TRUSTED_PUBLIC_KEY\ngoreemark editor-revision-verify-history GMDREV SIGNATURE TRUSTED_PUBLIC_KEY [...] (1-32 records, oldest first)\ngoreemark editor-revision-compare LEFT_GMDREV RIGHT_GMDREV\ngoreemark editor-revision-diff LEFT_GMDREV RIGHT_GMDREV (includes literal source text)\ngoreemark editor-revision-restore ABSOLUTE_GMDREV EXPECTED_SNAPSHOT_SHA256 NEW_ABSOLUTE_GMD\ngoreemark editor-revision-snapshot-encrypted ORIGINAL EXPECTED_SHA256 NEW_GMDREV_AGE RECIPIENT... (draft via stdin)\ngoreemark editor-revision-inspect-encrypted GMDREV_AGE IDENTITY\ngoreemark editor-revision-diff-encrypted LEFT_AGE LEFT_IDENTITY RIGHT_AGE RIGHT_IDENTITY (includes literal source text)\ngoreemark editor-revision-restore-plaintext GMDREV_AGE IDENTITY EXPECTED_SNAPSHOT_SHA256 NEW_ABSOLUTE_GMD");
        return Ok(());
    }
    if args.len() == 1 && args[0] == "--version" {
        println!("goreemark {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.first().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s,
            "pack" | "package-verify" | "package-inspect" | "package-render" | "package-get"
        )
    }) {
        return package_command(&args);
    }
    if args
        .first()
        .is_some_and(|s| s == "react" || s == "react-session")
    {
        return reactive_command(&args);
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
    let bytes = read_bounded(Path::new(&args[1]), MAX_SOURCE)?;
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
