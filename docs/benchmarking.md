# Benchmark protocol and interpretation

## Inputs and repetitions

The benchmark seed is `0x5eed0715`. Rust, C++, and Julia use the same xorshift
64-bit sequence and generate five decimal strings for each length:
8, 32, 128, 512, 2,048, 8,192, and 16,384 digits. Each method receives the same
input strings within its language. The harness warms up each method, calibrates
to a target batch near 10 ms, then records three runs for each input. The
summary reports the median and nearest-rank 10th/90th percentiles of those 15
samples.

The tested methods are two materialized digit maps, fused user-map evaluation,
direct streaming remainder, long-division remainder, weighted digit sum,
alternating three-digit blocks, and repeated `q - 2r` reduction. The repeated
reduction method is omitted at 16,384 digits.

## Native modulo baselines

The integer representations differ by language. Rust benchmarks parse-and-mod
and pre-parsed modulo only when the input fits `u128`; C++ does the same for
`uint64_t`; Julia uses `BigInt` at all sizes. These rows are useful per-language
baselines but are not an apples-to-apples cross-language experiment.

## Limits

Timings depend on compiler/runtime version, optimization flags, CPU,
virtualization, operating-system scheduling, and load. The Rust and C++
repeated-reduction implementations operate on decimal strings; Julia uses
`BigInt`. Results cannot establish universal language rankings or replace the
paper's CPython-specific experiment. The test suite demonstrates agreement on
its deterministic cases; it does not prove the theorem.
