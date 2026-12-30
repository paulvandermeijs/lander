#!/usr/bin/env bash
# Builds the browser version into web/dist, ready to publish or to serve.
#
# Needs the wasm32-unknown-unknown target, and wasm-bindgen in the exact
# version that Cargo.lock names.
set -euo pipefail

cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/web/lander.wasm"
dist=web/dist
rm -rf "$dist"
mkdir -p "$dist"

cargo build --profile web --target wasm32-unknown-unknown --bin lander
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
