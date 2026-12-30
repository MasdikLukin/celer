# Celer file I/O on Apple M2

Run from the project root with `cargo build --release --offline` followed by `python3 benchmarks/io/run.py`. The script builds each program once, uses a private temporary directory and verifies byte counts and written contents. Each result is the median of seven launches after one warm-up. The 32 MiB input has 262,144 ASCII lines of 128 bytes including LF. The block size is 64 KiB.

| Operation | Initial buffered implementation | 0.0.9.3 | Final MiB/s |
|---|---:|---:|---:|
| Read whole byte list | 11.64 ms | 10.64 ms | 3,008 |
| Read chunks | 8.60 ms | 6.92 ms | 4,623 |
| Read lines and count characters | 53.66 ms | 22.72 ms | 1,408 |
| Write chunks | 13.63 ms | 12.49 ms | 2,563 |
| Write lines | 26.65 ms | 15.24 ms | 2,100 |

The initial implementation used buffered C stdio and getline during development of this release. The previous public language version had no equivalent file API. Timings include process startup, opening files, transfers and closing. Compilation and output verification are excluded. OS caching is active. Writes flush to the kernel without an fsync. These results measure a warm workload and do not predict physical disk throughput or application performance on other systems.
