#!/usr/bin/env bash
# Builds the browser version into web/dist, ready to publish or to serve.
#
# Needs the wasm32-unknown-unknown target, and wasm-bindgen in the exact
# version that Cargo.lock names. Python with numpy and Pillow shrinks the models.
set -euo pipefail

cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
target="$CARGO_TARGET_DIR/wasm32-unknown-unknown/web/lander.wasm"
dist=web/dist
rm -rf "$dist"
mkdir -p "$dist"

# The program contains the models, so it's built from a copy with smaller ones.
copy="$CARGO_TARGET_DIR/web-source"
rm -rf "$copy"
mkdir -p "$copy"
cp -a Cargo.toml Cargo.lock src assets examples "$copy/"
python3 tools/models/shrink.py "$copy/src"
cargo build --manifest-path "$copy/Cargo.toml" \
    --profile web --target wasm32-unknown-unknown --bin lander
wasm-bindgen --target web --no-typescript --remove-name-section \
    --out-name lander --out-dir "$dist" "$target"

# An artifact takes files of up to 32 MiB, so the page joins the parts again.
split --bytes=24M --numeric-suffixes=0 --suffix-length=1 --additional-suffix=.wasm \
    "$dist/lander_bg.wasm" "$dist/lander-"
rm "$dist/lander_bg.wasm"
sizes="$(stat --format=%s "$dist"/lander-*.wasm | paste -sd,)"
sed "s|/\* SIZES \*/|$sizes|" web/index.html > "$dist/index.html"

# The picture on the artifact's card and in link previews.
cp web/thumb.jpg "$dist/"

ls -l "$dist"
