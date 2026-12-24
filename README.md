# Digitwise Negation by Seven

Rust, C++17, and Julia implementations for testing the methods in Amardeep
Singh's paper, “A Digitwise Negation Criterion for Divisibility by Seven:
Correctness, Variants, and a Computational Comparison” (15 December 2026).

This repository contains the implementation, tests, and new benchmark runs. It
does **not** include the paper PDF, figures, or previously reported raw data.
The mathematical statement is that either digit map satisfies
`T(N) ≡ -N (mod 7)`, so divisibility by seven is preserved.

## Implemented methods

- The paper's original digit map, including `0 → 7`, and the least-residue map,
  including `0 → 0`.
- Materialized transforms and fused transform/remainder scans.
- Direct streaming remainder, long-division remainder, weighted digit sum, and
  alternating three-digit blocks.
- Repeated `q - 2r` reduction, with its divisibility-only result.
- The unit-multiplier generalization for bases 2–36 when `2 ≤ modulus ≤ base`.
- Native integer modulo baselines within each language's available integer
  support: `u128` in Rust, `uint64_t` in C++, and arbitrary-precision `BigInt`
  in Julia.

All string APIs require non-empty ASCII digits and accept leading zeroes. They
do not parse long inputs through floating point or silently truncate them.

## Run the tests

Requirements: Rust, a C++17 compiler and Make, Julia 1.9 or newer, and Python 3
for benchmark aggregation. No third-party library is required by the package
code.

```sh
./scripts/verify.sh
```

Run a language suite directly:

```sh
cargo test --manifest-path rust/Cargo.toml
make -C cpp test
julia --project=julia julia/test/runtests.jl
```

Each language checks the paper's 1,003,386-case design: integers 0–1,000,000,
3,250 seeded decimal strings of 1–2,000 digits, and 135 structured cases up to
5,000 digits. The string-based methods, including repeated reduction, are
checked on this full set. Tests compare mapped residues to the `-N mod 7`
identity; other remainder methods are checked against streaming remainder.
Native integer or `BigInt` remainder is used wherever its input representation
supports the case. The generalization has independent base/modulus tests.

The exhaustive suite validates code, not the proof. The proof remains the
mathematical basis for all positive integers.

## Reproduce benchmark runs

```sh
./scripts/benchmark_all.sh
```

The harness uses the same seeded inputs, digit lengths, five inputs per length,
three measured runs per input, and approximately 10 ms target batches. It
omits repeated reduction at 16,384 digits, matching the paper's “not run”
entry. It writes raw per-run data and a median/p10/p90 summary under `results/`.

These are new Rust/C++/Julia measurements, not a reproduction of the paper's
CPython timing table. The C++ and Rust fixed-width native baselines only apply
to values that fit `uint64_t` or `u128`; Julia's `BigInt` baseline handles all
listed lengths. Repeated reduction is implemented with different underlying
integer representations in each language. Do not interpret cross-language
timings as a universal ranking or as a direct comparison to CPython.

## Project layout

- `rust/` — Rust crate, public library API, test suite, and CSV benchmark.
- `cpp/` — C++17 header/library, test executable, and CSV benchmark.
- `julia/` — Julia package, test suite, and CSV benchmark.
- `docs/` — method-to-paper map and benchmark protocol.
- `results/` — reproducible benchmark measurements and summarized results.

The paper and its references remain separate from this code repository. This
project makes no historical-priority claim and does not claim a runtime
advantage over direct remainder scanning.

## License

The MIT License applies to the source code and supporting files in this
repository only. It does not license the separate research paper or its text.
