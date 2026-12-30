# Celer 0.1.3 native math

Run `python3 benchmarks/0.1.3/compare.py /path/to/celer-0.1.2 target/release/celer` on macOS. The first two columns use list-backed std.vector/std.matrix and fixed-size built-ins respectively. Migrating the source is required to get this benefit. The Python baseline uses plain CPython without NumPy.

Median elapsed milliseconds on Apple Silicon, including process startup and output. Apple Clang 21 (-O2 for Celer, -O3 for C++), rustc 1.98.1 (-O), CPython 3.14.6. One warmup, five timed native runs and three timed Python runs, rotating order. The script compares numeric checksums with 1e-8 relative and absolute tolerance.

| Operation | Iterations | 0.1.2 | 0.1.3 | C++ | Rust | Python |
|---|---:|---:|---:|---:|---:|---:|
| Add 2D | 10M | 512.537 | 12.138 | 11.964 | 12.226 | 642.300 |
| Add and normalize | 10M | 1354.042 | 113.318 | 105.458 | 102.771 | 1766.744 |
| Dot product and advance | 10M | 515.313 | 13.484 | 11.934 | 12.491 | 1067.641 |
| Multiply 3×3 matrices | 1M | 304.415 | 7.884 | 6.432 | 7.961 | 3170.622 |
| Particle position and squared length | 1M | 96.859 | 3.852 | 3.518 | 3.604 | 100.368 |
| Rotate a point | 1M | 113.290 | 6.641 | 5.107 | 5.121 | 103.586 |

These are small compute kernels. The particle case streams generated positions without storing a million particles or rendering. The transform case uses homogeneous matrices in Celer and explicit scalar equations in the other implementations. Compilers can eliminate unused components. Startup and other work on the machine affect short tests. These measurements do not predict FPS or rank entire languages.
