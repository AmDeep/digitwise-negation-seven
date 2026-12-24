#!/usr/bin/env python3
"""Summarize raw per-input benchmark samples with only the Python standard library."""

import csv
import math
import sys
from collections import defaultdict


def percentile(values: list[int], fraction: float) -> int:
    ordered = sorted(values)
    index = max(0, math.ceil(fraction * len(ordered)) - 1)
    return ordered[index]


def main() -> int:
    groups: dict[tuple[str, str, int], list[int]] = defaultdict(list)
    for path in sys.argv[1:]:
        with open(path, newline="", encoding="utf-8") as stream:
            reader = csv.DictReader(stream)
            required = {"language", "method", "digits", "ns_per_call"}
            if set(reader.fieldnames or []) != {
                "language", "method", "digits", "input_index", "run", "iterations", "ns_per_call"
            }:
                raise ValueError(f"{path}: unexpected benchmark CSV columns")
            for row in reader:
                key = (row["language"], row["method"], int(row["digits"]))
                groups[key].append(int(row["ns_per_call"]))

    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["language", "method", "digits", "samples", "median_ns", "p10_ns", "p90_ns"])
    for (language, method, digits), values in sorted(groups.items()):
        ordered = sorted(values)
        middle = len(ordered) // 2
        median = ordered[middle] if len(ordered) % 2 else (ordered[middle - 1] + ordered[middle]) // 2
        writer.writerow([language, method, digits, len(values), median, percentile(values, .10), percentile(values, .90)])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
