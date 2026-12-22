#!/usr/bin/env bash
# Checksum-pinned toolchain for the x86_64 Linux CI runner.
set -euo pipefail

if [[ $(uname -s) != Linux || $(uname -m) != x86_64 ]]; then
  echo 'Use the official Trunk installation instructions for this platform.' >&2
  exit 1
fi

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
bin_dir=${1:-"$HOME/.cargo/bin"}
mkdir -p "$bin_dir"
bin_dir=$(cd -- "$bin_dir" && pwd)

tmp_dir=$(mktemp -d)
trap 'rm -r -- "$tmp_dir"' EXIT

trunk_version=0.22.3
bindgen_version=0.2.130
binaryen_version=version_131
tailwind_version=4.3.5

# Refuse to silently install tools differing from the app's build configuration.
python3 - "$script_dir/../Trunk.toml" "$trunk_version" "$bindgen_version" "$binaryen_version" "$tailwind_version" <<'PY'
import sys
import tomllib

with open(sys.argv[1], "rb") as config_file:
    config = tomllib.load(config_file)
expected = {
    "wasm_bindgen": sys.argv[3],
    "wasm_opt": sys.argv[4],
    "tailwindcss": sys.argv[5],
}
if config["trunk-version"] != f"={sys.argv[2]}" or any(
    config["tools"].get(key) != value for key, value in expected.items()
):
    raise SystemExit("Update pinned release downloads and checksums to match Trunk.toml")
PY

download() {
  local url=$1 checksum=$2 destination=$3
  curl --fail --silent --show-error --location --retry 3 "$url" --output "$destination"
  printf '%s  %s\n' "$checksum" "$destination" | sha256sum --check
}

trunk_archive="trunk-x86_64-unknown-linux-gnu.tar.gz"
download "https://github.com/trunk-rs/trunk/releases/download/v$trunk_version/$trunk_archive" \
  755255661b7742c87dcf7f966d71c5b0b36cc45ab937305f3a5d297c46f5e797 "$tmp_dir/$trunk_archive"
tar -xzf "$tmp_dir/$trunk_archive" -C "$tmp_dir" trunk
install -m 755 "$tmp_dir/trunk" "$bin_dir/trunk"

bindgen_dir="wasm-bindgen-$bindgen_version-x86_64-unknown-linux-musl"
bindgen_archive="$bindgen_dir.tar.gz"
download "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$bindgen_version/$bindgen_archive" \
  9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f "$tmp_dir/$bindgen_archive"
tar -xzf "$tmp_dir/$bindgen_archive" -C "$tmp_dir" "$bindgen_dir/wasm-bindgen"
install -m 755 "$tmp_dir/$bindgen_dir/wasm-bindgen" "$bin_dir/wasm-bindgen"

binaryen_dir="binaryen-$binaryen_version"
binaryen_archive="$binaryen_dir-x86_64-linux.tar.gz"
download "https://github.com/WebAssembly/binaryen/releases/download/$binaryen_version/$binaryen_archive" \
  b5bf1f0eaf17c63ee588ff7a5954dc8f6ce2c26989051c66f24dfe9ece3e46db "$tmp_dir/$binaryen_archive"
tar -xzf "$tmp_dir/$binaryen_archive" -C "$tmp_dir" "$binaryen_dir/bin/wasm-opt"
install -m 755 "$tmp_dir/$binaryen_dir/bin/wasm-opt" "$bin_dir/wasm-opt"

download "https://github.com/tailwindlabs/tailwindcss/releases/download/v$tailwind_version/tailwindcss-linux-x64" \
  e47695cee3f0d90623a91f3939b08bdee610eb5ad99340adff9d4145b284d6cc "$tmp_dir/tailwindcss"
install -m 755 "$tmp_dir/tailwindcss" "$bin_dir/tailwindcss"

"$bin_dir/trunk" --version
"$bin_dir/wasm-bindgen" --version
"$bin_dir/wasm-opt" --version
NO_COLOR=1 "$bin_dir/tailwindcss" --version > "$tmp_dir/tailwind-version.log" 2>&1
grep -F "tailwindcss v$tailwind_version" "$tmp_dir/tailwind-version.log" | sed -n '1p'
