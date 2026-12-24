#!/bin/sh
# Rebuild the wasm bundle and refresh the wasm-bindgen web output in dist/.
set -e
cd /tmp/eyves-rs
cargo build --target wasm32-unknown-unknown --release -p panel-web 2>&1 | grep -v "^ *Compiling panel-web" || true
wasm-bindgen --target web --out-dir dist target/wasm32-unknown-unknown/release/panel_web.wasm 2>&1 | grep -v target_features || true
ls -l dist/panel_web_bg.wasm
