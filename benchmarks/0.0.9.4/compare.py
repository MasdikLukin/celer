"""Run with two compiler paths. Time includes process startup, excludes native build."""
from pathlib import Path
from statistics import median
from subprocess import check_output
from sys import argv
from tempfile import TemporaryDirectory
from time import perf_counter

old, new = map(Path.resolve, map(Path, argv[1:]))
cases = {
    "forward": "".join(f"func step{i}(x: int) = step{i+1}(x) + 1\n" for i in range(300))
               + "func step300(x: int) = x\nprint(step0(0))",
    "append": '''var s = ""
for i in range(30000):
    s += "ab"
print(len(s))''',
    "slice": '''let s = input()
var n = 0
for i in range(4000):
    n += len(s[2:-2])
print(n)''',
    "dict": '''var d: dict[int,str] = {}
for i in range(250000):
    d[i] = "hello"
print(len(d), d[2000])''',
    "list": '''var a: list[int] = []
for i in range(10000):
    a.append(i)
var n = 0
for i in range(4000):
    let b=a[1:-1]
    n += b[i]
print(n)''',
    "path": '''import std.path as path
var n=0
for i in range(40000):
    n += len(path.absolute("a/b.txt"))
print(n)''',
    "csv": '''import std.csv as csv
let s = "ROWS"
var n = 0
for i in range(1000):
    n += len(csv.parse(s))
print(n)'''.replace("ROWS", "a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p\\n" * 32),
}
for fmt in ("json", "toml"):
    cases[fmt] = f'''import std.{fmt} as doc
let a=doc.array()
for i in range(500):
    a.push(i)
let obj=doc.object()
obj.set("data",a)
var n=0
for i in range(4000):
    n += obj.get("data").at(i % 500).as_int()
print(n)'''

with TemporaryDirectory() as tmp:
    for name, source in cases.items():
        cmds = []
        for i, compiler in enumerate((old, new)):
            root = Path(tmp) / str(i)
            root.mkdir(exist_ok=True)
            src = root / (name + ".cel")
            src.write_text(source+"\n")
            if name == "forward":
                cmds.append([compiler, "check", src])
            else:
                check_output([compiler, "build", src], cwd=root)
                cmds.append([root / "build" / name])
        data = ("Привет🙂" * 800 + "\n").encode() if name == "slice" else b""
        samples = [[], []]
        for r in range(-1, 9):
            results = []
            for i in (r % 2, 1-r % 2):
                start = perf_counter()
                results.append(check_output(cmds[i], cwd=tmp, input=data))
                if r >= 0:
                    samples[i].append((perf_counter()-start)*1000)
            assert results[0] == results[1], (name, results)
        a,b = map(median, samples)
        print(f"{name:10} {a:.3f} ms -> {b:.3f} ms   {a/b:.2f}x", flush=True)
