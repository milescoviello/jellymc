#!/usr/bin/env bash
set -euo pipefail

sudo DEBIAN_FRONTEND=noninteractive apt-get update -qq
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq \
    build-essential pkg-config git curl jq rsync unzip \
    libgtk-4-dev libadwaita-1-dev libmpv-dev libegl-dev xvfb \
    docker.io ffmpeg mpv >/dev/null
sudo usermod -aG docker "$USER"

if [ ! -x "$HOME/.cargo/bin/cargo" ]; then
    curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --component clippy,rustfmt
fi

"$HOME/.cargo/bin/cargo" --version
echo "provisioned"
