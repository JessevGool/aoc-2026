# Advent of Code 2026

## Benchmarks

<!-- benchmarks:start -->
Measured 2026-12-04 on Darwin arm64. Values are Criterion's estimated mean per run; input loading is excluded.

| Day | Part 1 | Part 2 |
| --- | ---: | ---: |
| 01 | 78.58 µs | 73.99 µs |
| 02 | 8.54 µs | 31.51 µs |
| 03 | 80.69 µs | 29.00 ms |
| 04 | 153.50 µs | 928.27 µs |
<!-- benchmarks:end -->

To refresh the table, run all benchmarks and update the README:

```bash
cargo bench --bench days
python3 scripts/update_benchmarks.py
```

Commit the updated README to show the results on GitHub. Criterion also writes
local HTML reports to `target/criterion/report/index.html`.
