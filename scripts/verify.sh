#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
JULIA_BIN="${JULIA_BIN:-julia}"

cargo fmt --manifest-path rust/Cargo.toml -- --check
cargo test --manifest-path rust/Cargo.toml
make -C cpp test
"$JULIA_BIN" --project=julia julia/test/runtests.jl

echo "Rust, C++, and Julia correctness suites passed."
