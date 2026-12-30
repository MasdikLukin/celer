# Celer 0.1.2 measurements

Apple Silicon macOS, release builds, milliseconds. Run from the repository root with the previous compiler saved as $OLD.

~~~sh
python3 benchmarks/0.1.2/compare.py "$OLD" target/release/celer
python3 benchmarks/0.0.9.4/compare.py "$OLD" target/release/celer
~~~

## One million integers

All versions create the same list and return 2499995000000. Times include process launch, allocation, traversal and printing. One warmup, twelve timed samples, rotating order. Build times are single observations with a fresh Celer cache and then an identical build. OS and toolchain caches are shared, so cold build times are sensitive to order.

| Program | Median runtime | First build | Rebuild |
|---|---:|---:|---:|
| 0.1.1 manual loop | 5.054 | 1379.9 | 370.0 |
| 0.1.2 manual loop | 5.054 | 341.51 | 5.24 |
| 0.1.2 filter, map and sum | 5.087 | 331.93 | 4.50 |

On this input the fused chain costs about 0.65% more than the manual loop. This small difference is insufficient to establish a speed advantage. A changed source file can miss the cache.

## Previous workloads

Each column pair is an independent run with nine timed samples per version. The first row checks compiler performance. The rest use compiled executables. JSON and TOML varied substantially in the first run. The second run did not reproduce that difference. Type checking and dictionary insertion were slower in both runs.

| Workload | 0.1.1 A | 0.1.2 A | 0.1.1 B | 0.1.2 B |
|---|---:|---:|---:|---:|
| forward | 4.917 | 5.092 | 5.369 | 5.565 |
| append | 2.702 | 2.720 | 2.991 | 3.140 |
| slice | 10.950 | 11.121 | 11.346 | 11.334 |
| dict | 4.097 | 4.170 | 4.002 | 4.190 |
| list | 7.970 | 8.468 | 8.206 | 8.129 |
| path | 18.993 | 18.912 | 19.479 | 19.491 |
| csv | 8.687 | 8.570 | 9.024 | 8.888 |
| json | 3.084 | 3.664 | 3.199 | 3.141 |
| toml | 14.799 | 11.797 | 3.184 | 3.211 |
