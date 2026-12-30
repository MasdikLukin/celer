"""Two release binaries and an unused output CSV path. No third-party modules."""
import csv
from pathlib import Path
from random import Random
from statistics import median
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns

root = Path(__file__).resolve().parent
compilers = {v: Path(p).resolve() for v, p in zip(("0.0.8", "0.0.9"), sys.argv[1:3]) if p != "-"}
for v, compiler in compilers.items():
    if subprocess.check_output([compiler, "version"], text=True).strip() != "Celer " + v:
        sys.exit(f"Expected {v} at {compiler}")
tasks = {
    "integer": ("0.0.3.1/src", "631985239"), "float": ("0.0.3.1/src", "0.928306743628115"),
    "primes": ("0.0.3.1/src", "78498"), "fibonacci": ("0.0.4", "2178309"),
    "lookup": ("0.0.6", "374998500000"), "squares": ("0.0.6", "2666664666667000000"),
    "points": ("0.0.7", "721433945846"), "events": ("0.0.7", "400007199993"),
    "main": ("0.0.8", "631985239"), "unicode": ("0.0.9", "360000"),
}
if sys.argv[4:]:
    tasks = {t: tasks[t] for t in sys.argv[4:]}
rng = Random(9)
with TemporaryDirectory() as tmp, open(sys.argv[3], "x") as out:
    large = Path(tmp) / "functions.cel"
    large.write_text("".join(f"func step{i}(x: int) -> int = x + {i}\n" for i in range(2500)) +
                     "".join(f"print(step{i}(1))\n" for i in range(2500)))
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["version","task","phase","round","ms","bytes"])
    for phase,count in [("check",7),("build",3),("run",31 if sys.argv[4:] else 11)]:
        cases = [(v,t) for v in compilers for t in (["functions"] if phase=="check" else tasks)]
        times = {case: [] for case in cases}
        for i in range(-1, count):
            rng.shuffle(cases)
            for v,t in cases:
                wd = Path(tmp)/v
                wd.mkdir(exist_ok=True)
                src = large if t=="functions" else root.parent/tasks[t][0]/(t+".cel")
                binary = wd/"build"/t
                cmd = [binary] if phase=="run" else [compilers[v],phase,src]
                start = perf_counter_ns()
                answer = subprocess.check_output(cmd,cwd=wd,timeout=40)
                ms = (perf_counter_ns()-start)/1e6
                if phase=="run" and answer.decode().strip()!=tasks[t][1]:
                    raise ValueError((v,t,answer))
                if i>=0:
                    writer.writerow([v,t,phase,i,ms,binary.stat().st_size if binary.exists() else 0])
                    times[v,t].append(ms)
        for case,series in sorted(times.items()):
            print(phase,*case,round(median(series),3),flush=True)
