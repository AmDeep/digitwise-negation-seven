# Recorded benchmark run

Generated on 24 December 2026 with `scripts/benchmark_all.sh`.

## Environment

- Linux x86_64, kernel 6.18.70
- Intel Xeon Platinum 8581C @ 2.30 GHz, 4 logical CPUs available
- Rust 1.88.0 (`--release`)
- GCC 16.2.0, C++17 (`-O2`)
- Julia 1.11.5

The shared virtualized host may have variable CPU scheduling. Treat these
numbers as one reproducible run, not a stable hardware benchmark.

## Selected medians

Nanoseconds per call, median of 15 per-input run samples. The listed methods
are all string-based algorithms, not native integer baselines.

| Digits | Language | Materialized user map | Fused user map | Streaming remainder | 3-digit blocks |
|---:|---|---:|---:|---:|---:|
| 2,048 | Rust | 12,291 | 10,756 | 9,554 | 3,222 |
| 2,048 | C++ | 12,169 | 10,400 | 10,314 | 3,025 |
| 2,048 | Julia | 10,462 | 9,789 | 8,075 | 2,953 |
| 16,384 | Rust | 84,512 | 84,150 | 71,694 | 23,999 |
| 16,384 | C++ | 95,475 | 80,212 | 79,778 | 24,202 |
| 16,384 | Julia | 76,515 | 74,220 | 60,739 | 21,334 |

At 2,048 digits, alternating three-digit blocks had the lowest median among
the seven string algorithms in this run. At 16,384 digits, streaming remainder
was faster than the materialized and fused transforms in all three languages;
the alternating-block implementation was fastest overall in Rust, C++, and
Julia's recorded medians for that length. This demonstrates implementation-
and size-dependent tradeoffs, not a universal ranking. The digitwise transform
is not shown to be faster than direct streaming.

Repeated `q - 2r` at 2,048 digits measured 239,958 ns in Rust, 734,566 ns in
C++, and 1,501,291 ns in Julia. These implementations use different numeric
representations, so these values are not a direct language comparison.

## Files and counts

- `rust-raw.csv`: 885 measurements
- `cpp-raw.csv`: 855 measurements
- `julia-raw.csv`: 1,035 measurements
- `benchmark-summary.csv`: 185 method/size summaries with median, p10, and p90

The raw CSVs are the source of the selected medians. Re-run the documented
harness to replace them with fresh measurements.
