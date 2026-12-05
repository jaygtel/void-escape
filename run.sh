#!/usr/bin/env bash
# Builds the game for the browser and serves it on port 8000.
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/void-escape.wasm void_escape.wasm
# index.html loads Macroquad's JavaScript loader from this folder; fetch it once.
[ -f mq_js_bundle.js ] || curl -fsSL -o mq_js_bundle.js https://not-fl3.github.io/miniquad-samples/mq_js_bundle.js
echo "Void Escape is running: open the forwarded port 8000 in your browser (Ctrl+C to stop)."
basic-http-server -a 0.0.0.0:8000 .
