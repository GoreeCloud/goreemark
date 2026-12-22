set -eu
test "$#" = 3 || { echo "Usage: bash tools/check_native_encrypted_catalog.sh ENGINE QT_EDITOR_TEST_BINARY AGE_KEYGEN" >&2; exit 2; }
b=$(realpath "$1"); native=$(realpath "$2"); keygen=$(realpath "$3")
repo=$(cd "$(dirname "$0")/.." && pwd -P)
umask 077
t=$(mktemp -d);t=$(realpath "$t")
trap 'rm -rf -- "$t"' EXIT
for k in record catalog open;do "$keygen" -o "$t/$k.key" 2>/dev/null;chmod 600 "$t/$k.key";done
recipient=$("$keygen" -y "$t/record.key");catalog_recipient=$("$keygen" -y "$t/catalog.key")
cp "$t/catalog.key" "$t/open.key";chmod 644 "$t/open.key"
printf '<!-- goreemark:0.1 -->\r\n# Original\r\n' > "$t/source.gmd"
cp "$t/source.gmd" "$t/before"
rev=$(sha256sum "$t/source.gmd"|cut -d' ' -f1)
for pair in 'a One' 'z Two' 'gone Missing';do
 set -- $pair
 printf '<!-- goreemark:0.1 -->\n# %s\n' "$2" | "$b" editor-revision-snapshot-encrypted "$t/source.gmd" "$rev" "$t/$1.gmdrev.age" "$recipient" >/dev/null
done
printf '<!-- goreemark:0.1 -->\n# Plain\n' | "$b" editor-revision-snapshot "$t/source.gmd" "$rev" "$t/plain.gmdrev" >/dev/null
"$b" editor-catalog-create "$t/plain.gmdcat" "$t/plain.gmdrev" >/dev/null
"$b" editor-catalog-inspect "$t/plain.gmdcat" > "$t/plain-reply.json"
"$b" editor-catalog-create-encrypted "$t/missing.gmdcat.age" "$t/record.key" "$catalog_recipient" "$t/gone.gmdrev.age" >/dev/null
rm "$t/gone.gmdrev.age"
printf bad > "$t/bad.gmdcat.age";printf bad > "$t/confused.gmdcat.age";printf bad > "$t/vanish.gmdcat.age"
# Forward to the real engine except for one valid reply of the wrong catalog type and one engine that disappears.
cat > "$t/engine" <<SHIM
#!/bin/sh
if [ "\$1" = editor-catalog-inspect-encrypted ] && [ "\$2" = "$t/confused.gmdcat.age" ];then exec /bin/cat "$t/plain-reply.json";fi
if [ "\$2" = "$t/vanish.gmdcat.age" ];then /bin/rm -- "$t/engine";exit 1;fi
exec "$b" "\$@"
SHIM
chmod 700 "$t/engine"
cp "$t/a.gmdrev.age" "$t/a.before";cp "$t/z.gmdrev.age" "$t/z.before"
GMD_ENGINE="$t/engine" GMD_DOCUMENT="$t/source.gmd" GMD_ECAT_A="$t/a.gmdrev.age" GMD_ECAT_Z="$t/z.gmdrev.age" GMD_ECAT_PLAIN="$t/plain.gmdrev" \
 GMD_ECAT_NEW="$t/history.gmdcat.age" GMD_ECAT_MISSING="$t/missing.gmdcat.age" GMD_ECAT_BAD="$t/bad.gmdcat.age" GMD_ECAT_CONFUSED="$t/confused.gmdcat.age" GMD_ECAT_VANISH="$t/vanish.gmdcat.age" \
 GMD_ECAT_RECORD_KEY="$t/record.key" GMD_ECAT_KEY="$t/catalog.key" GMD_ECAT_OPEN_KEY="$t/open.key" GMD_ECAT_RECIPIENT="$catalog_recipient" \
 QT_QUICK_BACKEND=software timeout 60s xvfb-run -a "$native" -input "$repo/native/tests/tst_encrypted_catalog.qml" -o -,txt
cmp "$t/source.gmd" "$t/before";cmp "$t/a.gmdrev.age" "$t/a.before";cmp "$t/z.gmdrev.age" "$t/z.before"
test "$(stat -c %a "$t/history.gmdcat.age")" = 600
head -c 21 "$t/history.gmdcat.age" | grep -qx 'age-encryption.org/v1'
if grep -aqE 'gmdrev|goreemark' "$t/history.gmdcat.age";then echo "Plaintext metadata found in encrypted catalog" >&2;exit 1;fi
# The native result is confirmed separately through the CLI against a second catalog of the same records.
"$b" editor-catalog-create-encrypted "$t/second.gmdcat.age" "$t/record.key" "$catalog_recipient" "$t/a.gmdrev.age" "$t/z.gmdrev.age" >/dev/null
"$b" editor-catalog-inspect-encrypted "$t/history.gmdcat.age" "$t/catalog.key" > "$t/first.json"
"$b" editor-catalog-inspect-encrypted "$t/second.gmdcat.age" "$t/catalog.key" > "$t/second.json"
cmp "$t/first.json" "$t/second.json"
test "$(find "$t" -maxdepth 1 -name '.goreemark-stage-*' | wc -l)" = 0
echo "Native encrypted catalog: separate CLI readback, ciphertext-only output, source and records preserved"
