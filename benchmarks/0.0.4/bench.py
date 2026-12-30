"""Compare two releases on identical inputs and record the recursion baseline."""
import csv
from pathlib import Path
from random import Random
from statistics import median
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns

root = Path(__file__).resolve().parent
compilers = {"0.0.3.1": Path(sys.argv[1]).resolve(), "0.0.4": Path(sys.argv[2]).resolve()}
for version, compiler in compilers.items():
    if subprocess.check_output([compiler,"version"],text=True).strip() != "Celer "+version:
        sys.exit(f"Expected {version} at {compiler}")
answers = {"integer":631985239, "float":0.928306743628115, "primes":78498, "fibonacci":2178309}
cases = [(v,t) for v in compilers for t in answers if t!="fibonacci" or v=="0.0.4"]
rng = Random(4)
with TemporaryDirectory() as tmp, open(sys.argv[3],"x") as out:
    writer = csv.writer(out,lineterminator="\n")
    writer.writerow(["version","task","phase","round","ms","bytes"])
    for phase,count in [("build",5),("run",11)]:
        timings = {case:[] for case in cases}
        for i in range(-1,count):
            rng.shuffle(cases)
            for version,task in cases:
                wd = Path(tmp)/version
                wd.mkdir(exist_ok=True)
                src = root if task=="fibonacci" else root.parent/"0.0.3.1"/"src"
                binary = wd/"build"/task
                command = [compilers[version],"build",src/(task+".cel")] if phase=="build" else [binary]
                start = perf_counter_ns()
                result = subprocess.check_output(command,cwd=wd,timeout=30)
                elapsed = (perf_counter_ns()-start)/1e6
                if phase=="run" and float(result)!=answers[task]:
                    raise ValueError((version,task,result))
                if i>=0:
                    writer.writerow([version,task,phase,i,elapsed,binary.stat().st_size])
                    timings[version,task].append(elapsed)
        for case,series in sorted(timings.items()):
            print(phase,*case,round(median(series),3),flush=True)
