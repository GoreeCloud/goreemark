set -eu
test "$#" = 2 || { echo "Usage: bash tools/check_native_guarded_save.sh ENGINE QT_EDITOR_TEST_BINARY" >&2; exit 2; }
b=$(realpath "$1"); native=$(realpath "$2")
repo=$(cd "$(dirname "$0")/.." && pwd -P)
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
umask 077
for mode in LF CRLF lost; do
 t=$(mktemp -d "$root/save-test.XXXXXX"); t=$(realpath "$t")
 python3 - "$t" "$mode" <<'PY'
import pathlib,sys
p=pathlib.Path(sys.argv[1]);sep=b"\n" if sys.argv[2]=="LF" else b"\r\n"
original=sep.join([b"<!-- goreemark:0.1 -->",b"# Original",b""])
first=original+sep+b"First edit"+sep
second=first+b"Second edit"+sep
for n,d in [("source.gmd",original),("before",original),("first",first),("second",second)]: (p/n).write_bytes(d)
PY
 engine="$b"; lost=0
 if [ "$mode" = lost ];then
  lost=1
  python3 - "$b" "$t/engine" <<'WRAPPER'
import pathlib,shlex,sys
engine=shlex.quote(sys.argv[1])
pathlib.Path(sys.argv[2]).write_text('#!/bin/sh\nif [ "$1" = editor-replace-local-with-receipt ]; then\n '+engine+' "$@" >/dev/null || exit 1\n exit 1\nfi\nexec '+engine+' "$@"\n')
WRAPPER
  chmod 700 "$t/engine"; engine="$t/engine"
 fi
 GMD_RECOVERY="$t/fenced-draft.gmdrecover" GMD_ENGINE="$engine" GMD_DOCUMENT="$t/source.gmd" GMD_SAVE_BACKUP="$t/backup.gmd" GMD_SAVE_RECEIPT="$t/intent.gmdtxn" GMD_SAVE_BACKUP2="$t/backup2.gmd" GMD_SAVE_RECEIPT2="$t/intent2.gmdtxn" GMD_SAVE_LOST_REPLY="$lost" QT_QUICK_BACKEND=software timeout 45s xvfb-run -a "$native" -input "$repo/native/tests/tst_guarded_save.qml" -o -,txt
 cmp "$t/backup.gmd" "$t/before"
 if [ "$mode" = lost ]; then cmp "$t/source.gmd" "$t/first";test ! -e "$t/backup2.gmd";test ! -e "$t/intent2.gmdtxn"; "$b" editor-recover "$t/fenced-draft.gmdrecover" > "$t/recovery.json";else cmp "$t/source.gmd" "$t/second";cmp "$t/backup2.gmd" "$t/first";fi
 python3 - "$t" "$mode" "$b" <<'PY'
import pathlib,sys,json,hashlib,subprocess
p=pathlib.Path(sys.argv[1]);b=sys.argv[3]
for receipt,before,after in [("intent.gmdtxn","before","first")]+([] if sys.argv[2]=="lost" else [("intent2.gmdtxn","first","second")]):
 r=json.loads(subprocess.check_output([b,"editor-read-save-receipt",str(p/receipt)]))["intent"]
 for key,name in [("before",before),("after",after)]:assert r[key]==hashlib.sha256((p/name).read_bytes()).hexdigest()
if sys.argv[2]=="lost":
 r=json.loads((p/"recovery.json").read_text()); assert r["revision"]==hashlib.sha256((p/"before").read_bytes()).hexdigest() and "First edit" in r["source"]
print("Verified "+sys.argv[2]+" exact source, backups and receipt revisions")
PY
done
