set -eu
test "$#" = 2 || { echo "Usage: bash tools/check_native_catalog.sh ENGINE QT_EDITOR_TEST_BINARY" >&2; exit 2; }
b=$(realpath "$1"); native=$(realpath "$2")
repo=$(cd "$(dirname "$0")/.." && pwd -P)
umask 077
t=$(mktemp -d);t=$(realpath "$t")
trap 'rm -rf -- "$t"' EXIT
printf '<!-- goreemark:0.1 -->\r\n# Original\r\n' > "$t/source.gmd"
cp "$t/source.gmd" "$t/before"
rev=$(sha256sum "$t/source.gmd"|cut -d' ' -f1)
for pair in 'a One' 'z Two' 'gone Missing';do
 set -- $pair
 printf '<!-- goreemark:0.1 -->\n# %s\n' "$2" | "$b" editor-revision-snapshot "$t/source.gmd" "$rev" "$t/$1.gmdrev"
done
"$b" editor-catalog-create "$t/missing.gmdcat" "$t/gone.gmdrev" >/dev/null
rm "$t/gone.gmdrev"
printf bad > "$t/bad.gmdcat"
cp "$t/a.gmdrev" "$t/a.before";cp "$t/z.gmdrev" "$t/z.before"
GMD_ENGINE="$b" GMD_DOCUMENT="$t/source.gmd" GMD_CAT_LEFT="$t/a.gmdrev" GMD_CAT_RIGHT="$t/z.gmdrev" GMD_CAT_NEW="$t/history.gmdcat" GMD_CAT_MISSING="$t/missing.gmdcat" GMD_CAT_BAD="$t/bad.gmdcat" QT_QUICK_BACKEND=software timeout 45s xvfb-run -a "$native" -input "$repo/native/tests/tst_catalog.qml" -o -,txt
cmp "$t/source.gmd" "$t/before";cmp "$t/a.gmdrev" "$t/a.before";cmp "$t/z.gmdrev" "$t/z.before"
"$b" editor-catalog-create "$t/independent.gmdcat" "$t/a.gmdrev" "$t/z.gmdrev" >/dev/null
cmp "$t/history.gmdcat" "$t/independent.gmdcat"
echo "Native catalog exact independent readback and source/records preserved"
