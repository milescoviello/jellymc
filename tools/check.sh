#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

step() { printf '\n== %s\n' "$*"; }

step "format"
(cd rust && cargo fmt --all --check)

step "clippy, warnings as errors"
(cd rust && cargo clippy --locked --workspace --all-targets -- -D warnings)

step "tests"
display=""
if [ "$(uname)" = Linux ] && [ -z "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    command -v xvfb-run >/dev/null || { echo "The GTK tests need a display: install xvfb (xvfb-run)."; exit 1; }
    display="xvfb-run -a"
fi
(cd rust && $display cargo test --locked --workspace)

if [ "$(uname)" = Linux ]; then
    step "Linux release updater"
    sh tools/test-linux-update.sh
fi

if [ "$(uname)" = Darwin ] && [ "${CHECK_IOS:-1}" = 1 ]; then
    step "iPhone app"
    JELLYMC_IOS_TARGETS="${JELLYMC_IOS_TARGETS:-sim}" bash tools/ios-core/build.sh
    "${XCODEBUILD:-xcodebuild}" test -project Jellymc.xcodeproj -scheme Jellymc \
        -destination "${IOS_DESTINATION:-platform=iOS Simulator,name=iPhone 17 Pro}" \
        CODE_SIGN_STYLE=Manual CODE_SIGN_IDENTITY="-" DEVELOPMENT_TEAM=""
fi

step "all passed"
