#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/jellymc-updater-test.XXXXXXXX")
trap 'rm -rf -- "$tmp"' EXIT
asset=jellymc-linux-x86_64
prefix="$tmp/test prefix"
export PREFIX="$prefix" FIXTURE="$tmp/assets"
mkdir -p "$FIXTURE" "$tmp/bin" "$prefix/bin" "$tmp/tmp"
export TMPDIR="$tmp/tmp"
printf 'previous binary\n' > "$prefix/bin/jellymc"
cp "$prefix/bin/jellymc" "$tmp/original"
cat > "$tmp/bin/curl" <<'MOCK'
#!/bin/sh
set -eu
out=''
for arg do
    if [ "$out" = next ]; then out=$arg; continue; fi
    [ "$arg" != --output ] || out=next
    url=$arg
done
case "$url" in
    https://github.com/milescoviello/jellymc/releases/download/linux-latest/*) ;;
    *) exit 2 ;;
esac
cp "$FIXTURE/${url##*/}" "$out"
MOCK
chmod +x "$tmp/bin/curl"
export PATH="$tmp/bin:$PATH"
cp /bin/true "$FIXTURE/$asset"
printf '%064d  %s\n' 0 "$asset" > "$FIXTURE/SHA256SUMS"
if sh "$root/Linux/jellymc-update" --no-restart; then
    printf 'A corrupted release must not install.\n' >&2; exit 1
fi
cmp "$tmp/original" "$prefix/bin/jellymc"
(cd "$FIXTURE" && sha256sum "$asset" > SHA256SUMS)
sh "$root/Linux/jellymc-update" --check
cmp "$tmp/original" "$prefix/bin/jellymc"
sh "$root/Linux/install.sh"
cmp "$FIXTURE/$asset" "$prefix/bin/jellymc"
test -x "$prefix/bin/jellymc-update"
for size in 64 128 256 512; do
    test -s "$prefix/share/icons/hicolor/${size}x$size/apps/com.milescoviello.jellymc.png"
done
grep -Fx "Exec=\"$prefix/bin/jellymc\"" "$prefix/share/applications/com.milescoviello.jellymc.desktop"
cp /bin/false "$FIXTURE/$asset"
(cd "$FIXTURE" && sha256sum "$asset" > SHA256SUMS)
env -u PREFIX "$prefix/bin/jellymc-update" --no-restart
cmp "$FIXTURE/$asset" "$prefix/bin/jellymc"
sh "$root/Linux/install.sh" --uninstall
test ! -e "$prefix/bin/jellymc"
test ! -e "$prefix/bin/jellymc-update"
printf 'Linux release installer and updater checks passed.\n'
