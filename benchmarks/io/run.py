"""Time compiled Celer programs against a temporary, warm 32 MiB file."""
from pathlib import Path
import sys
from statistics import median
from subprocess import run, check_output, DEVNULL
from tempfile import TemporaryDirectory
from time import perf_counter

compilers = [Path(arg).resolve() for arg in sys.argv[1:]] or [
    Path(__file__).resolve().parents[2] / "target/release/celer"
]
mib = 32
cases = {
    "read_bytes": 'print(len(fs.read_bytes("data")))',
    "read chunks": '''let stream = fs.open("data", "rb")
var total = 0
while stream.has_next():
    total += len(stream.read_bytes())
stream.close()
print(total)''',
    "read lines": '''let stream = fs.open("data")
var total = 0
while stream.has_next():
    total += len(stream.read_line()) + 1
stream.close()
print(total)''',
    "write chunks": '''let data = fs.read_bytes("block")
let stream = fs.open("out", "wb")
for i in range(512):
    stream.write_bytes(data)
stream.close()
print(fs.size("out"))''',
    "write lines": '''let line = fs.read("line")
let stream = fs.open("out", "w")
for i in range(262144):
    stream.write_line(line)
stream.close()
print(fs.size("out"))''',
}
with TemporaryDirectory() as name:
    root = Path(name)
    line = b"c" * 127
    block = (line + b"\n") * 512
    (root / "line").write_bytes(line)
    (root / "block").write_bytes(block)
    (root / "data").write_bytes(block * 512)
    for label, source in cases.items():
        (root / "sample.cel").write_text("import std.fs as fs\n" + source + "\n")
        samples = [[] for _ in compilers]
        for i,cli in enumerate(compilers):
            run([cli,"build","sample.cel"], cwd=root, check=True, stdout=DEVNULL)
            (root / "build/sample").rename(root / f"sample{i}")
        for r in range(16 if len(compilers)>1 else 8):
            indices = range(len(compilers))
            for i in (reversed(indices) if r%2 else indices):
                start = perf_counter()
                result = check_output([root / f"sample{i}"], cwd=root)
                samples[i].append(perf_counter() - start)
                assert int(result) == mib * 1024**2
                if label.startswith("write"):
                    assert (root / "out").read_bytes() == (root / "data").read_bytes()
        for i,times in enumerate(samples):
            elapsed = median(times[1:])
            prefix = f"[{i+1}] " if len(compilers)>1 else ""
            print(f"{prefix}{label:14} {elapsed*1000:6.2f} ms {mib/elapsed:7.1f} MiB/s")
