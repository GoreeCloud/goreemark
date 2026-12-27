"""The installed folder that carries its own Qt.

Usage: python3 tools/check_native_folder.py PREFIX
PREFIX is an installation of a build configured with -DGOREEMARK_WITH_QT=ON. The programs start
from there without a Qt SDK in their environment, and may load Qt only from that folder.
Requires xvfb-run, xwininfo, xprop and ldd.
"""
import os, pathlib, re, subprocess, sys, tempfile
from check_native_start import PROGRAMS, installed

UNWANTED = ("plugins/qmltooling", "plugins/tls", "plugins/networkinformation", "plugins/generic", "plugins/egldeviceintegrations", "qml/QtTest")


def main():
    prefix = pathlib.Path(sys.argv[1]).resolve()
    for name in ("bin/goreemark", "plugins/platforms/libqxcb.so", "plugins/platforms/libqwayland.so", "lib/libQt6Quick.so.6",
                 "share/doc/goreemark/LICENSE", "share/doc/goreemark/THIRD-PARTY.md", *(f"bin/{b}" for b, _ in PROGRAMS.values())):
        assert (prefix / name).is_file(), name
    assert not [u for u in UNWANTED if (prefix / u).exists()]
    clean = {k: v for k, v in os.environ.items() if k in ("PATH", "HOME", "USER", "LANG", "TMPDIR")}
    files = [f for f in prefix.rglob("*") if f.is_file() and not f.is_symlink()]
    assert all(f.resolve().is_relative_to(prefix) for f in prefix.rglob("*") if f.is_symlink())
    for f in files:
        assert not f.stat().st_mode & 0o022, f"others may change {f}"
        if ".so" in f.name or f.parent.name == "bin" and f.suffix != ".conf":
            needed = subprocess.run(["ldd", str(f)], env=clean, capture_output=True, text=True, timeout=60).stdout
            assert "not found" not in needed, (f, needed)
            for path in re.findall(r"libQt6\S+ => (\S+)", needed):
                assert pathlib.Path(path).resolve().is_relative_to(prefix), (f, path)
    with tempfile.TemporaryDirectory(prefix="gmd-native-folder-") as tmp:
        home = pathlib.Path(tmp).resolve()
        documents = home / "documents"
        documents.mkdir(mode=0o700)
        good, bad = b"<!-- goreemark:0.1 -->\n# Start\n\nA paragraph.\n", b"<!-- goreemark:0.1 -->\n\xff\xfe\n"
        (documents / "good.gmd").write_bytes(good)
        (documents / "bad.gmd").write_bytes(bad)
        shown = {**clean, "HOME": str(home), "XDG_CONFIG_HOME": str(home / "config"), "XDG_DATA_HOME": str(home / "data"), "XDG_CACHE_HOME": str(home / "cache"), "QT_QUICK_BACKEND": "software"}
        subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1280x1024x24 -noreset", sys.executable, "-B", __file__, "--installed", str(prefix), str(documents)], env=shown, check=True, timeout=240)
        assert (documents / "good.gmd").read_bytes() == good and (documents / "bad.gmd").read_bytes() == bad
    print(f"Self-contained folder passed: {len(files)} files, {sum(f.stat().st_size for f in files) // 1000000} MB")


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--installed":
        installed(pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]))
    elif len(sys.argv) == 2:
        main()
    else:
        sys.exit(__doc__)
