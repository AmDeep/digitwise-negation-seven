# Paper-to-code map

| Paper section | Repository support |
|---|---|
| 2–3: digit maps and congruence proof | `transform`, both map tables, residue-identity tests |
| 4: leading-zero and size behavior | Fixed-width transform output, explicit `0 → 7` / `0 → 0` examples |
| 5.1: streaming/Horner remainder | `streaming_remainder` |
| 5.2: periodic weighted sum | `weighted_remainder` |
| 5.3: alternating three-digit blocks | `alternating_three_digit_remainder` |
| 5.4: repeated last-digit reduction | `repeated_reduction_divisible` |
| 5.5: long-division and native modulo | `long_division_remainder`; bounded native integer tests and Julia `BigInt` |
| 6–7: complexity and finite-state interpretation | Algorithm APIs and method-level benchmarks; proof remains in the paper |
| 8.1: correctness testing | Exhaustive, seeded-random, and structured test generation in all three languages |
| 8.2–9: timing protocol and comparison | Per-language benchmark scripts and generated raw/summary CSVs |
| 10: radix/modulus generalization | `transform_radix` and `radix_remainder` |
| Appendix A: reference transform | Direct equivalents of both digit tables and materialized transform |
| Appendix B: reproducibility | `scripts/verify.sh`, `scripts/benchmark_all.sh`, and environment manifest |

The paper's original figures and raw CPython measurements were not supplied as
separate assets. Results in this repository are new measurements from the
included implementations.
