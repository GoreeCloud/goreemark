"""Independent OpenSSH SSHSIG interoperability using ephemeral synthetic keys."""
import os
import pathlib
import subprocess
import sys
import tempfile

NAMESPACE = "goreemark-gmdx-v1"

def main():
    binary = pathlib.Path(sys.argv[1]).resolve()
    doc = pathlib.Path(__file__).resolve().parents[1] / "examples" / "budget.gmd"
    env = dict(os.environ)
    env.pop("SSH_AUTH_SOCK", None)
    env.pop("SSH_AGENT_PID", None)
    def run(*args, input=None, check=True):
        return subprocess.run([str(a) for a in args], input=input, capture_output=True,
                              check=check, timeout=10, env=env)
    def gmd(*args, check=True):
        return run(binary, *args, check=check)
    with tempfile.TemporaryDirectory(prefix="gmdx-sign-test-") as temp:
        root = pathlib.Path(temp)
        key = root / "synthetic-test-key"
        wrong = root / "wrong-test-key"
        for k in [key, wrong]:
            run("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "synthetic-test-only", "-f", k)
        public = key.with_suffix(".pub")
        wrong_public = wrong.with_suffix(".pub")
        resource = root / "note.txt"
        resource.write_bytes(b"synthetic resource\n")
        package = root / "example.gmdx"
        package.write_bytes(gmd("pack", doc, f"note.txt={resource}").stdout)
        payload = package.read_bytes()
        sig = root / "example.gmdx.sig"
        sig.write_bytes(run("ssh-keygen", "-Y", "sign", "-f", key, "-n", NAMESPACE,
                            "-O", "hashalg=sha512", input=payload).stdout)
        allowed = root / "allowed-signers"
        allowed.write_text("test namespaces=\"goreemark-gmdx-v1\" " + public.read_text())
        run("ssh-keygen", "-Y", "verify", "-f", allowed, "-I", "test",
            "-n", NAMESPACE, "-s", sig, input=payload)
        result = gmd("package-auth-verify", package, sig, public)
        fingerprint = run("ssh-keygen", "-lf", public).stdout.decode().split()[1]
        assert result.stdout == f"authenticated gmdx:1 (signer {fingerprint})\n".encode()
        assert gmd("package-auth-get", package, sig, public, "document.gmd").stdout == doc.read_bytes()
        assert gmd("package-auth-get", package, sig, public, "resources/note.txt").stdout == resource.read_bytes()
        assert gmd("package-auth-render", package, sig, public).stdout == gmd("package-render", package).stdout
        def deny(*args):
            r = gmd(*args, check=False)
            assert r.returncode != 0 and not r.stdout
        for command in ["package-auth-verify", "package-auth-render", "package-auth-get"]:
            suffix = ["document.gmd"] if command.endswith("-get") else []
            deny(command, package, sig, wrong_public, *suffix)
        # A fully valid replacement archive with a recomputed manifest still fails authentication.
        resource.write_bytes(b"changed resource\n")
        package.write_bytes(gmd("pack", doc, f"note.txt={resource}").stdout)
        assert gmd("package-verify", package).returncode == 0
        deny("package-auth-render", package, sig, public)
        package.write_bytes(payload)
        sig.write_bytes(run("ssh-keygen", "-Y", "sign", "-f", key, "-n", "file",
                            "-O", "hashalg=sha512", input=payload).stdout)
        deny("package-auth-get", package, sig, public, "document.gmd")
        sig.write_bytes(run("ssh-keygen", "-Y", "sign", "-f", key, "-n", NAMESPACE,
                            "-O", "hashalg=sha256", input=payload).stdout)
        deny("package-auth-verify", package, sig, public)
        sig.write_bytes(b"bad signature")
        deny("package-auth-render", package, sig, public)
        sig.unlink()
        deny("package-auth-render", package, sig, public)
    print("Independent OpenSSH signing, trust, authenticated render/get and downgrade-denial checks passed")

if __name__ == "__main__":
    main()
