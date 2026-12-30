"""Compare two representations of the same alternating missing values."""
from pathlib import Path
from statistics import median
from subprocess import check_output
from tempfile import TemporaryDirectory
from time import perf_counter

compiler = Path(__file__).resolve().parents[2] / 'target/release/celer'
cases = {
    'sentinel': ('int', '-1', 'if x != -1:\n        total += x'),
    'narrow': ('int?', 'null', 'if x != null:\n        total += x'),
    'fallback': ('int?', 'null', 'total += x ?? 0'),
}
with TemporaryDirectory() as folder:
    root = Path(folder)
    programs = []
    for name, (ty, missing, body) in cases.items():
        path = root / (name + '.cel')
        path.write_text(f'''let n = int(input())
var data: list[{ty}] = []
for i in range(2048):
    if i % 2 == 0:
        data.append(i)
    else:
        data.append({missing})
var total = 0
for i in range(n):
    let x = data[i % 2048]
    {body}
print(total)
''')
        check_output([compiler, 'build', path], cwd=root)
        programs.append(root / 'build' / name)
    samples = {p.name: [] for p in programs}
    for r in range(-1, 12):
        for p in programs[r % 3:] + programs[:r % 3]:
            start = perf_counter()
            output = check_output([p], input=b'20480000\n', cwd=root)
            elapsed = perf_counter() - start
            assert int(output) == 1024 * 1023 * 10000
            if r >= 0:
                samples[p.name].append(elapsed * 1000)
    for name, times in samples.items():
        print(f'{name:10} {median(times):.3f} ms')
