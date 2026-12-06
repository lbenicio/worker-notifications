#!/usr/bin/env bash
set -euo pipefail

project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

if ! command -v rustup >/dev/null 2>&1; then
  if ! command -v curl >/dev/null 2>&1; then
    echo "Rust is not installed and curl is unavailable." >&2
    exit 1
  fi
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable --target wasm32-unknown-unknown
fi

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
rustup target add wasm32-unknown-unknown

if ! command -v worker-build >/dev/null 2>&1 || [[ "$(worker-build --version)" != "0.9.0" ]]; then
  cargo install --locked --version 0.9.0 worker-build
fi

cd "$project_dir"
worker-build --release --out-dir build .
