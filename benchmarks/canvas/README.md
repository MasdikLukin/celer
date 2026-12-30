# Canvas renderer checks

Run from the repository root on macOS with an active graphical session. The first command also builds the embedded adapter and generated C++ declarations. The GUI test opens seven windows for eight frames each. Omit CELER_TEST_GUI to compile the examples without launching them.

```sh
CELER_TEST_GUI=1 cargo test --release --offline canvas_build
HEADER=$(ls -t target/release/build/celer-*/out/canvas.hpp | head -1)
clang++ -std=c++17 -O2 -fobjc-arc -I"$(dirname "$HEADER")" canvas/tests/render.mm -framework Cocoa -framework Metal -framework QuartzCore -framework MetalKit -framework AVFoundation -o /tmp/canvas-check
/tmp/canvas-check /tmp/canvas-preview.png
clang++ -std=c++17 -O2 -fobjc-arc -I"$(dirname "$HEADER")" benchmarks/canvas/render.mm -framework Cocoa -framework Metal -framework QuartzCore -framework MetalKit -framework AVFoundation -o /tmp/canvas-bench
/tmp/canvas-bench
```

The [pixel test](../../canvas/tests/render.mm) renders a panel into a readable Metal texture, checks sample colors and verifies that a simulated click is consumed once. The optional argument saves the test image. For a finite smoke test of a Celer program, set CELER_CANVAS_FRAMES to a small positive integer.

## Apple M2 results for 0.0.9.2

| Scene | Median | 95th percentile |
|---|---:|---:|
| 2,000 moving circles | 0.520 ms | 1.336 ms |
| 100 rotating cubes | 0.395 ms | 0.615 ms |
| 2,000 retained moving circles | 0.507 ms | 0.750 ms |
| 100 rotating instances of prism.obj (8 triangles each) | 0.440 ms | 0.659 ms |

The previous 0.0.9.1 run recorded 0.529 ms median for immediate circles and 0.444 ms for cubes. Run-to-run variation can exceed these differences. Mesh loading is outside the timed interval. The test also checks STL parsing, textured pixels, animation replacement, callback dispatch, synthetic AppKit input events and muted WAV playback.

The [benchmark](render.mm) uses the same native drawing routines and command encoder as the embedded adapter. It draws into a 1280 × 720 Metal texture, discards 10 warm-up frames and measures 120 frames per scene. The measured interval includes CPU geometry construction, submission and waiting for GPU completion. Window creation, shader compilation, Celer application logic, input polling, display presentation and refresh-rate pacing are excluded. Results are specific to these workloads and hardware.
