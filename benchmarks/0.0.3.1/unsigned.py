"""Supplementary control. The Celer program is unchanged."""
import csv
from pathlib import Path
import random
import statistics
import subprocess
import sys
import tempfile
import time

root=Path(__file__).resolve().parent
celer=Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as d, open(sys.argv[2],'x') as out:
    src=root/'src'
    tools=[
        [celer,'build',src/'integer.cel'],
        ['/usr/bin/clang++','-std=c++17','-O3',src/'unsigned.cpp','-o','cpp'],
        ['rustc','-C','opt-level=3',src/'unsigned.rs','-o','rust']
    ]
    for cmd in tools:
        subprocess.run(cmd,cwd=d,check=True)
    writer=csv.writer(out)
    writer.writerow(['variant','round','ms'])
    samples={'build/integer':[], 'cpp':[], 'rust':[]}
    rng=random.Random(303)
    for i in range(-1,11):
        for name in rng.sample(list(samples),3):
            start=time.perf_counter_ns()
            value=subprocess.check_output([Path(d)/name])
            ms=(time.perf_counter_ns()-start)/1e6
            if int(value)!=631985239:
                raise ValueError(value)
            if i>=0:
                samples[name].append(ms)
                writer.writerow([name,i,ms])
    for name,values in samples.items():
        print(name,statistics.median(values))
