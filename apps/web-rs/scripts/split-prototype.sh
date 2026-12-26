#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
node scripts/build-version.mjs
dist="$PWD/dist"
mkdir -p "$dist"

CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS='-C link-arg=--emit-relocs' \
  cargo build --locked -p guru-web --bin guru-web --profile web-release --target wasm32-unknown-unknown

wasm-split-cli ../../target/wasm32-unknown-unknown/web-release/guru-web.wasm "$dist" \
  --target web --out-name guru_web --cost-model none
wasm-bindgen --keep-lld-exports --target web --out-name guru_web --out-dir "$dist" "$dist/guru_web.wasm"
rm "$dist/guru_web.wasm"
for chunk in "$dist"/*.wasm; do
  wasm-opt -Oz -o "$chunk.optimized" "$chunk"
  mv "$chunk.optimized" "$chunk"
done

tailwindcss -i src/styles.css -o "$dist/styles.css" --minify
cp .generated/version.json "$dist/version.json"
node --input-type=module <<'JS'
import { readFileSync, writeFileSync } from 'node:fs';
const index = readFileSync('index.html', 'utf8');
writeFileSync('dist/index.html', index
  .replace('<link data-trunk rel="tailwind-css" href="src/styles.css" />', '<link rel="stylesheet" href="/styles.css" />')
  .replace('<link data-trunk rel="copy-file" href=".generated/version.json" />', '')
  .replace('<link data-trunk rel="rust" data-bin="guru-web" data-wasm-opt="z" />', '<script type="module">import init from "/guru_web.js"; await init();</script>'));
JS
wc -c "$dist"/*.wasm
