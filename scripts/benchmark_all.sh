#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
JULIA_BIN="${JULIA_BIN:-julia}"
mkdir -p results

cargo run --release --manifest-path rust/Cargo.toml --bin d7-bench > results/rust-raw.csv
make -C cpp build/d7-bench
./cpp/build/d7-bench > results/cpp-raw.csv
"$JULIA_BIN" --project=julia julia/benchmark/benchmark.jl > results/julia-raw.csv
python3 scripts/summarize_benchmarks.py \
    results/rust-raw.csv results/cpp-raw.csv results/julia-raw.csv \
    > results/benchmark-summary.csv
echo "Wrote raw benchmark runs and results/benchmark-summary.csv."
