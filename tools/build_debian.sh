#!/usr/bin/env bash
# Run in the pinned Debian build container, with /source read-only and /output writable.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends \
  ca-certificates curl git python3 build-essential pkg-config libssl-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libwayland-dev desktop-file-utils

mkdir -p /build
tar -C /source --exclude=.git --exclude=target --exclude=dist --exclude=__pycache__ -cf - . | tar -C /build -xf -
cd /build
export CARGO_HOME=/cargo RUSTUP_HOME=/rustup
export PATH="$CARGO_HOME/bin:$PATH"
version="$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["rust-version"])')"
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/rustup-init.sh
sh /tmp/rustup-init.sh -y --profile minimal --default-toolchain "$version" \
  --target x86_64-unknown-linux-gnu --no-modify-path
python3 -m unittest discover -s tools/tests -v
desktop-file-validate packaging/debian/io.github.buddylindsey.sawdraft.desktop
cargo build --locked --release --target x86_64-unknown-linux-gnu
python3 tools/package_deb.py --binary target/x86_64-unknown-linux-gnu/release/sawdraft \
  --tag "${RELEASE_TAG:-}" --output /output
