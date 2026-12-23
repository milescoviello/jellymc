#!/usr/bin/env bash
set -euo pipefail

REPO=$(cd "$(dirname "$0")/../.." && pwd)
CARGO=${CARGO:-$HOME/.cargo/bin/cargo}
export CARGO_INCREMENTAL=0
export IPHONEOS_DEPLOYMENT_TARGET=${IPHONEOS_DEPLOYMENT_TARGET:-18.0}
TARGETS=${JELLYMC_IOS_TARGETS:-"sim device"}
PROFILE=${JELLYMC_IOS_PROFILE:-release}

cd "$REPO/rust"
TARGET_DIR=${CARGO_TARGET_DIR:-$REPO/rust/target}
FLAG=""
[ "$PROFILE" = release ] && FLAG="--release"

put() {
    cmp -s "$1" "$2" || cp "$1" "$2"
}

build_target() {
    local target=$1
    echo "== jellymc-ffi for $target ($PROFILE)"
    # shellcheck disable=SC2086
    "$CARGO" build -p jellymc-ffi --target "$target" $FLAG
}

case " $TARGETS " in
    *" sim "*)
        build_target aarch64-apple-ios-sim
        build_target x86_64-apple-ios
        mkdir -p "$REPO/rust/ios/libs/sim"
        lipo -create \
            "$TARGET_DIR/aarch64-apple-ios-sim/$PROFILE/libjellymc_ffi.a" \
            "$TARGET_DIR/x86_64-apple-ios/$PROFILE/libjellymc_ffi.a" \
            -output "$TARGET_DIR/libjellymc_ffi-sim.a"
        put "$TARGET_DIR/libjellymc_ffi-sim.a" "$REPO/rust/ios/libs/sim/libjellymc_ffi.a"
        ;;
esac
case " $TARGETS " in
    *" sim-x86 "*)
        build_target x86_64-apple-ios
        mkdir -p "$REPO/rust/ios/libs/sim"
        put "$TARGET_DIR/x86_64-apple-ios/$PROFILE/libjellymc_ffi.a" "$REPO/rust/ios/libs/sim/libjellymc_ffi.a"
        ;;
esac
case " $TARGETS " in
    *" sim-arm "*)
        build_target aarch64-apple-ios-sim
        mkdir -p "$REPO/rust/ios/libs/sim"
        put "$TARGET_DIR/aarch64-apple-ios-sim/$PROFILE/libjellymc_ffi.a" "$REPO/rust/ios/libs/sim/libjellymc_ffi.a"
        ;;
esac
case " $TARGETS " in
    *" device "*)
        build_target aarch64-apple-ios
        mkdir -p "$REPO/rust/ios/libs/aarch64-apple-ios"
        put "$TARGET_DIR/aarch64-apple-ios/$PROFILE/libjellymc_ffi.a" "$REPO/rust/ios/libs/aarch64-apple-ios/libjellymc_ffi.a"
        ;;
esac

case " $TARGETS " in
    *" device "*) LIBRARY="$TARGET_DIR/aarch64-apple-ios/$PROFILE/libjellymc_ffi.a" ;;
    *" sim-arm "*) LIBRARY="$TARGET_DIR/aarch64-apple-ios-sim/$PROFILE/libjellymc_ffi.a" ;;
    *) LIBRARY="$TARGET_DIR/x86_64-apple-ios/$PROFILE/libjellymc_ffi.a" ;;
esac
[ -f "$LIBRARY" ] || { echo "no library to read the bindings from: $LIBRARY" >&2; exit 1; }
echo "== bindings from $LIBRARY"
fresh=$(mktemp -d)
trap 'rm -rf "$fresh"' EXIT
CARGO_PROFILE_RELEASE_DEBUG=0 "$CARGO" run --release -p uniffi-bindgen -- generate \
    --library "$LIBRARY" \
    --language swift \
    --out-dir "$fresh"
for file in "$fresh"/*.swift "$fresh"/*.h; do
    perl -ni -e 'print unless m{^\s*//}' "$file"
done
out="$REPO/App/Generated/JellymcFFI"
mkdir -p "$out"
for file in "$fresh"/*; do
    put "$file" "$out/${file##*/}"
done
for file in "$out"/*; do
    [ -e "$fresh/${file##*/}" ] || rm -f "$file"
done

echo "done: rust/ios/libs/ and App/Generated/JellymcFFI/"
