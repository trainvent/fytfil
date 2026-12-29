#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

target=wasm32-unknown-unknown
out=target/site
bindgen=wasm-bindgen
if [[ -x target/tools/bin/wasm-bindgen ]]; then
  bindgen=target/tools/bin/wasm-bindgen
fi
bindgen=${WASM_BINDGEN:-$bindgen}

cargo build --locked --target "$target" --profile web
mkdir -p "$out/assets"
"$bindgen" --target web --no-typescript --remove-name-section --remove-producers-section --out-dir "$out" "target/$target/web/fytfil.wasm"
cp web/index.html "$out/"
cp assets/* "$out/assets/"
