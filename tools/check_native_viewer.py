"""Native form host and all five structured viewer modes.

Usage: python3 tools/check_native_viewer.py ENGINE QT_FORM_HOST_TEST_BINARY AGE_KEYGEN
Disposable synthetic fixtures only. Requires ssh-keygen and xvfb-run.
"""
import os, pathlib, subprocess, sys, tempfile
from check_media import fixture

if len(sys.argv) != 4:
    sys.exit(__doc__)
engine, native, keygen = (pathlib.Path(p).resolve() for p in sys.argv[1:])
repo = pathlib.Path(__file__).resolve().parent.parent
clean = {k: v for k, v in os.environ.items() if not k.startswith(("GMD_", "SSH_A"))}


def run(*args, data=None):
    return subprocess.run([str(a) for a in args], input=data, capture_output=True, check=True, timeout=30, env=clean).stdout


def private(path, data):
    path.write_bytes(data)
    path.chmod(0o600)
    return path


def qt(test, label, document, **env):
    values = {**clean, "GMD_ENGINE": str(engine), "GMD_DOCUMENT": str(document), "QT_QUICK_BACKEND": "software"}
    values.update({k: str(v) for k, v in env.items()})
    r = subprocess.run(["xvfb-run", "-a", str(native), "-input", str(repo / "native/tests" / test), "-o", "-,txt"],
                       env=values, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
    text = r.stdout.decode(errors="replace")
    totals = [line for line in text.splitlines() if line.startswith("Totals:")]
    assert r.returncode == 0 and len(totals) == 1 and " 0 failed, 0 skipped" in totals[0], text
    print(label, totals[0])


with tempfile.TemporaryDirectory(prefix="gmd-native-viewer-") as tmp:
    p = pathlib.Path(tmp).resolve()
    p.chmod(0o700)
    document = repo / "examples/native-viewer.gmd"
    package = private(p / "fixture.gmdx", run(engine, "pack", document, f"sample.png={private(p / 'sample.png', fixture())}"))
    identity = p / "identity"
    run(keygen, "-o", identity)
    identity.chmod(0o600)
    recipient = run(keygen, "-y", identity).decode().strip()
    encrypted = private(p / "fixture.gmdx.age", run(engine, "package-encrypt", package, recipient))
    run("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", p / "signer")
    signature = private(p / "signature", run("ssh-keygen", "-Y", "sign", "-f", p / "signer", "-n", "goreemark-gmdx-v1",
                                             "-O", "hashalg=sha512", data=package.read_bytes()))
    signer = {"GMD_SIGNATURE": signature, "GMD_PUBLIC_KEY": p / "signer.pub"}
    before = {f: f.read_bytes() for f in p.iterdir()}
    qt("tst_form.qml", "form", repo / "examples/reactive-budget.gmd")
    for mode, source, extra in (
            ("viewer-host", document, {}),
            ("viewer-package-host", package, {}),
            ("viewer-auth-host", package, signer),
            ("viewer-decrypt-host", encrypted, {"GMD_IDENTITY": identity}),
            ("viewer-decrypt-auth-host", encrypted, {"GMD_IDENTITY": identity, **signer})):
        qt("tst_viewer.qml", mode, source, GMD_VIEWER_MODE=mode, **extra)
    assert {f: f.read_bytes() for f in p.iterdir()} == before  # nothing changed, no decrypted copy written
print("Native form and viewer scenarios passed; fixtures unchanged and no plaintext copy written")
