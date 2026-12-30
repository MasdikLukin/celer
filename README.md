<p align="center"><img src="docs/site/mark.svg" width="82" alt="Celer logo"></p>
<h1 align="center">Celer</h1>
<p align="center"><strong>Simple by design. Fast by nature.</strong></p>
<p align="center"><a href="#performance">Performance</a> · <a href="#quick-start">Quick start</a> · <a href="docs/Celer-Docs.zip">Offline manual</a> · <a href="#games">Games</a> · <a href="CHANGELOG.md">Changelog</a></p>

**10 million vector additions in 12.14 ms.** On Apple Silicon, switching from the list-based API in 0.1.2 to inline `vec2` values in 0.1.3 cut the median from 512.54 ms to 12.14 ms. [Compare all six workloads with Rust, C++ and Python](benchmarks/0.1.3/README.md).

**One million integers in 5.09 ms.** Build a list, keep the even numbers, multiply each by ten and sum them. Celer compiles the entire chain into one native loop over the list.

```python
var data: list[int] = []
for i in range(1000000):
    data.append(i)

print(data.filter(x => x % 2 == 0).map(x => x * 10).sum())
```

## Performance

| Celer 0.1.2 · same input, same result | Median time |
| --- | ---: |
| Handwritten loop | 5.054 ms |
| `filter` → `map` → `sum` | **5.087 ms** |

Just **33 microseconds** separated the two medians. Both include process startup, building the list and printing the result. Measured on Apple Silicon running macOS, 12 timed runs per program after warmup. [Reproduce the benchmark and see other workloads](benchmarks/0.1.2/README.md).

Celer combines static typing, type inference and indentation-based syntax with native compilation. Start with one file, grow into modules, and build 2D or 3D games with the bundled Canvas library.

**[Download Celer 0.1.3 and Studio](https://github.com/MasdikLukin/celer/releases/tag/v0.1.3)** · macOS arm64 · Windows x64 · Linux x64

**Developer preview · 0.1.3** — The language and APIs are evolving. The reference build environment is Apple Silicon macOS. Windows and Linux x86-64 previews include an Electron desktop host and Zig.

![Celer Studio editing the Sky Relay game loop](docs/screenshots/studio.png)

## Quick start

On macOS 14 or newer with Apple Silicon, install Rust with Cargo, Xcode Command Line Tools and Python 3. From the repository root, build the compiler and run a sample.

```sh
cargo build --release --offline
target/release/celer run Studio/examples/src/geometry.cel
```

The sample prints `Distance: 5.00 km`. To try your own program, save this as `hello.cel`.

```python
from std.math import sqrt

func distance(x: float, y: float) -> float:
    return sqrt(x * x + y * y)

let length = distance(3.0, 4.0)
print("Distance: {length:.2f} km")
```

```sh
target/release/celer check hello.cel
target/release/celer run hello.cel
target/release/celer build hello.cel
```

Top-level statements run directly. You can also define `func main()`. The [compiler](docs/compiler.md) is written in Rust and uses Clang to turn generated C++17 or LLVM IR into native executables.

## New in 0.1.3

```python
let start = vec2(4, 6)
let goal = vec2(7, 10)
print(start.move_towards(goal, 2))
print(100km / 2h)
```

Explore [native vectors](Studio/examples/native_vectors.cel), [units](Studio/examples/units.cel), [quaternions](Studio/examples/cube3d.cel) and [particles](Studio/examples/particles.cel). See [release notes and limitations](docs/0.1.3.md).

## New in 0.1.2

```celer
let numbers = [1, 2, 3, 4, 5, 6]
let total = numbers
    .filter(x => x % 2 == 0)
    .map(x => x * 10)
    .sum()
print(total) // 120
```

Try [lambdas and spread](Studio/examples/pipeline.cel), [Unicode and pipelines](Studio/examples/words.cel), [standard modules](Studio/examples/toolkit.cel) and [timers](Studio/examples/measure.cel). Read the [desktop release notes](docs/0.1.2.md) before installing or distributing preview builds.

## New in 0.1.1

Use an optional type when a value can be missing. A null check makes the inner type available inside the branch.

```python
let name: str? = "Celer"
if name != null:
    print(name.upper())
let age = int.parse("unknown") ?? 18
print(age)
```

Try [safe indexing and defaults](Studio/examples/nullable.cel), [returning errors with Result](Studio/examples/results.cel) and [closing files on early return](Studio/examples/recovery.cel). Open the bundled manual with F1. See [performance measurements](benchmarks/0.1.1/README.md).

## New in 0.1.0

Use `:=` to declare a mutable variable with an inferred type. A comma separates multiple return values and lets you swap two variables. The count in `repeat` is evaluated once.

```python
func bounds(a: int, b: int):
    return a if a < b else b, b if a < b else a

test "Ordering":
    lo, hi := bounds(9, 3)
    assert lo == 3 and hi == 9
    lo, hi = hi, lo
    assert lo == 9
```

Run `target/release/celer test` from the repository root to discover tests, or specify a file such as `Studio/examples/testing.cel`. Each test starts in a fresh process. Top-level setup runs for every case. The test runner skips `func main()`.

Try [multiple returns](Studio/examples/pairs.cel), [rounds and percentages](Studio/examples/rounds.cel) and [tests](Studio/examples/testing.cel). See [native code comparisons](benchmarks/0.1.0/README.md).

## Celer Studio

```sh
bash Studio/build.sh
open "Studio/Celer Studio.app"
```

Use **⇧⌘T** to test the active file or click **▶** next to an individual test. Pick a project from **Examples**, then press **Run**. Place the cursor on a function name and press **F1** for context help. Studio and the manual support English, Ukrainian and Russian.

| [Example browser](Studio/examples) | [Offline documentation](docs/Celer-Docs.zip) |
| --- | --- |
| ![Celer examples](docs/screenshots/examples.png) | ![Celer Docs](docs/screenshots/manual.png) |

For offline reading, download and extract [Celer-Docs.zip](docs/Celer-Docs.zip) and open `index.html`. In a checkout, open `docs/index.html` directly.

For optional Windows and Linux x86-64 export, run `bash Studio/install-export-sdk.sh` before building Studio. This downloads Zig 0.14.1. [Canvas](docs/canvas.md) uses Metal on macOS and OpenGL on Windows and Linux. See [export options](docs/export.md).

## Games

Open either folder in Studio and select **Project → Run**. Both games include the Celer source and assets.

| [Ember Trail · 2D](example_games/EmberTrail2D) | [Sky Relay · 3D](example_games/SkyRelay3D) |
| --- | --- |
| ![Ember Trail](example_games/EmberTrail2D/preview.png) | ![Sky Relay](example_games/SkyRelay3D/preview.png) |

## Development

Run `cargo test --release --offline` to check the compiler and native programs. The [specification](SPECIFICATION.md) includes planned features. Check the [examples](Studio/examples), [file APIs](docs/files.md) and [benchmarks](benchmarks) for the current implementation.

Contributions are welcome. For language changes, please open an issue with a short example and the expected behavior before starting a large patch.

[MIT license](LICENSE) · Vendored dependencies retain their respective licenses in [compiler/io/vendor](compiler/io/vendor) and [Studio/ui/cm](Studio/ui/cm).
