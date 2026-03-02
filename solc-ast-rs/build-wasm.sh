#!/bin/bash
set -e
wasm-pack build --target web --out-dir web/wasm -- --features wasm
echo "WASM build complete: web/wasm/"
