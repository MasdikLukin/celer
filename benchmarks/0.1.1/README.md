# Celer 0.1.1 on Apple Silicon

## Optional values

Run `python3 benchmarks/0.1.1/optional.py` from the project root after a release build. Each native program sums 20,480,000 items from a 2,048-element list with alternating present and missing entries. All three outputs are checked against the same integer. Times include process startup and exclude compilation. The script warms up once, rotates execution order and takes the median of 12 runs per program.

| Representation | Median, ms |
|---|---:|
| int with -1 reserved for absence | 15.248 |
| int? narrowed by if x != null | 15.130 |
| int? with x ?? 0 | 15.534 |

The spread is small for this workload. The optional representation stores a presence flag alongside the value. This loop fits in cache and says little about memory use in larger arrays or the cost of error propagation.

## Previous workloads

Run `python3 benchmarks/0.0.9.4/compare.py /path/to/0.1.0 target/release/celer`. One warmup and nine timed runs per version, alternating order and checking equal output. The first row measures compiler checking. The others time already built programs including startup. Values below are medians in milliseconds from the final run on the same Mac. Small differences varied between runs.

| Workload | 0.1.0 | 0.1.1 |
|---|---:|---:|
| Check forward references | 4.632 | 4.782 |
| String append | 3.404 | 3.223 |
| String slice | 11.329 | 11.461 |
| Dictionary | 4.200 | 4.105 |
| List | 8.187 | 8.274 |
| Paths | 19.144 | 19.046 |
| CSV | 8.847 | 8.627 |
| JSON | 3.394 | 3.254 |
| TOML | 3.447 | 3.282 |
