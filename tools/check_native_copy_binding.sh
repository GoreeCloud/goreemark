set -eu
test "$#" = 2 || { echo "Usage: bash tools/check_native_copy_binding.sh ENGINE QT_EDITOR_TEST_BINARY" >&2; exit 2; }
b=$(realpath "$1"); native=$(realpath "$2")
repo=$(cd "$(dirname "$0")/.." && pwd -P)
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
umask 077
for mode in LF CRLF collision lost; do
 t=$(mktemp -d "$root/copy-test.XXXXXX"); t=$(realpath "$t")
 python3 - "$t" "$mode" <<'PY'
import pathlib,sys
p=pathlib.Path(sys.argv[1]);sep=b"\n" if sys.argv[2]=="LF" else b"\r\n"
before=sep.join([b"<!-- goreemark:0.1 -->",b"# Original",b""])
first=before+sep+b"Copy edit"+sep
for n,data in [("source.gmd",before),("before",before),("first",first),("second",first+b"Second edit"+sep)]: (p/n).write_bytes(data)
PY
 engine="$b"; failure=""
 if [ "$mode" = collision ]; then
  failure=collision; printf 'existing' > "$t/copy.gmd"
 elif [ "$mode" = lost ]; then
  failure=lost
  python3 - "$b" "$t/engine" <<'PY'
import pathlib,shlex,sys
engine=shlex.quote(sys.argv[1])
pathlib.Path(sys.argv[2]).write_text('#!/bin/sh\nif [ "$1" = editor-save-as ]; then\n '+engine+' "$@" >/dev/null || exit 1\n exit 1\nfi\nexec '+engine+' "$@"\n')
PY
  chmod 700 "$t/engine";engine="$t/engine"
 fi
 GMD_ENGINE="$engine" GMD_DOCUMENT="$t/source.gmd" GMD_COPY="$t/copy.gmd" GMD_SAVE_BACKUP="$t/backup.gmd" GMD_SAVE_RECEIPT="$t/intent.gmdtxn" GMD_COPY_FAILURE="$failure" QT_QUICK_BACKEND=software timeout 45s xvfb-run -a "$native" -input "$repo/native/tests/tst_copy_binding.qml" -o -,txt
 cmp "$t/source.gmd" "$t/before"
 case "$mode" in
 LF|CRLF) cmp "$t/copy.gmd" "$t/second";cmp "$t/backup.gmd" "$t/first"
  python3 - "$b" "$t" <<'PY'
import pathlib,sys,json,subprocess,hashlib
p=pathlib.Path(sys.argv[2]);r=json.loads(subprocess.check_output([sys.argv[1],"editor-read-save-receipt",str(p/"intent.gmdtxn")]))["intent"]
assert r["source"]=="copy.gmd"
assert r["before"]==hashlib.sha256((p/"first").read_bytes()).hexdigest()
assert r["after"]==hashlib.sha256((p/"second").read_bytes()).hexdigest()
PY
 ;;
 collision) test "$(cat "$t/copy.gmd")" = existing;test ! -e "$t/backup.gmd";test ! -e "$t/intent.gmdtxn";;
 lost) cmp "$t/copy.gmd" "$t/first";test ! -e "$t/backup.gmd";test ! -e "$t/intent.gmdtxn";;
 esac
 echo "$mode: verified copy binding and original preservation"
done
