"""Run from any directory. Arguments: celer executable and a new CSV path."""
import csv
from pathlib import Path
import random
from statistics import median
import subprocess
import sys
import tempfile
from time import perf_counter_ns

src = Path(__file__).resolve().parent
celer = Path(sys.argv[1]).resolve()
expected = {
    "append": sum(i % 1009 for i in range(3000000)),
    "squares": 1999999 * 2000000 * 3999999 // 6,
    "lookup": 4 * 3 * 249999 * 250000 // 2,
}
expected["reserved"] = expected["append"]
for cmd in [[celer,"version"], ["clang++","--version"], ["rustc","--version"], [sys.executable,"--version"]]:
    print(subprocess.check_output(cmd, text=True).splitlines()[0], flush=True)
with tempfile.TemporaryDirectory() as wd:
    cases = []
    for task in expected:
        cpp = Path(wd) / (task + "-cpp")
        rust = Path(wd) / (task + "-rs")
        subprocess.run([celer,"build",src/(task+".cel")], cwd=wd, stdout=subprocess.DEVNULL, check=True)
        subprocess.run(["clang++","-std=c++17","-O2","-D"+task.upper(),src/"tasks.cpp","-o",cpp],check=True)
        subprocess.run(["rustc","-C","opt-level=2","--cfg",task,src/"tasks.rs","-o",rust],check=True)
        for lang, cmd in [("Celer",[Path(wd)/"build"/task]), ("C++",[cpp]),
                          ("Rust",[rust]), ("Python",[sys.executable,src/"tasks.py",task])]:
            cases.append((task,lang,cmd))
    rng = random.Random(6)
    series = {(t,l): [] for t,l,_ in cases}
    with open(sys.argv[2],"x") as out:
        rows = csv.writer(out, lineterminator="\n")
        rows.writerow(["task","language","round","ms","result"])
        for i in range(-1,11):
            rng.shuffle(cases)
            for task,lang,cmd in cases:
                start = perf_counter_ns()
                value = subprocess.check_output(cmd, timeout=30)
                ms = (perf_counter_ns()-start)/1e6
                if int(value)!=expected[task]:
                    raise ValueError((task,lang,value))
                if i>=0:
                    series[task,lang].append(ms)
                    rows.writerow([task,lang,i,ms,int(value)])
        for key, times in sorted(series.items()):
            print(*key,round(median(times),3))
