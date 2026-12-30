"""Compare identical work with and without an import and the preceding release."""
import csv
import random
import subprocess
import sys
import tempfile
from pathlib import Path
from statistics import median
from time import perf_counter_ns

src = Path(__file__).resolve().parent
old, new = (Path(p).resolve() for p in sys.argv[1:3])
for cli, version in [(old, "0.0.7"), (new, "0.0.8")]:
    if subprocess.check_output([cli, "version"], text=True).strip() != "Celer " + version:
        sys.exit("Expected Celer " + version)
cases = {"0.0.7": old, "0.0.8": new, "modules": new}
rng = random.Random(8)
with tempfile.TemporaryDirectory() as tmp, open(sys.argv[3], "x") as out:
    table = csv.writer(out, lineterminator="\n")
    table.writerow(["case", "phase", "round", "ms", "bytes"])
    main, step = (src / "main.cel").read_text(), (src / "step.cel").read_text()
    for case in cases:
        wd = Path(tmp) / case
        wd.mkdir()
        (wd / "step.cel").write_text(step)
        (wd / "main.cel").write_text(main if case == "modules" else main.replace("from step import step\n", step))
    for phase, count in [("check", 21), ("build", 9), ("run", 15)]:
        series = {case: [] for case in cases}
        for i in range(-1, count):
            order = list(cases)
            rng.shuffle(order)
            for case in order:
                wd = Path(tmp) / case
                binary = wd / "build/main"
                cmd = [binary] if phase == "run" else [cases[case], phase, "main.cel"]
                start = perf_counter_ns()
                answer = subprocess.check_output(cmd, cwd=wd, timeout=30)
                ms = (perf_counter_ns()-start)/1e6
                if phase == "run" and answer.strip() != b"631985239":
                    raise ValueError(answer)
                if i >= 0:
                    series[case].append(ms)
                    table.writerow([case, phase, i, ms, binary.stat().st_size if binary.exists() else 0])
        for case, times in series.items():
            print(phase, case, round(median(times), 3), flush=True)
