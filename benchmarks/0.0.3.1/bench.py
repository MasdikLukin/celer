"""Compare two Celer compilers and standard toolchains in a fresh build directory."""
import argparse
import csv
from pathlib import Path
import random
import statistics
import subprocess
import sys
import tempfile
import time

root = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument('baseline', type=Path, help='path to Celer 0.0.3')
parser.add_argument('current', type=Path, help='path to Celer 0.0.3.1')
parser.add_argument('--out', type=Path, required=True, help='new directory')
args = parser.parse_args()
compilers = {'0.0.3': args.baseline.resolve(), '0.0.3.1': args.current.resolve()}
for version, exe in compilers.items():
    reported = subprocess.check_output([exe, 'version'], text=True).strip()
    if reported != 'Celer '+version:
        sys.exit(f'{exe}: expected {version}, found {reported}')
args.out.mkdir(parents=True, exist_ok=False)
rng = random.Random(303)
answers = {'start': 42, 'integer': 631985239, 'float': 0.928306743628115, 'primes': 78498}
languages = [*compilers, 'Rust', 'C++', 'RustChecked']
pairs = [(t,l) for t in answers for l in languages]
rows = []

def measure(task, lang, phase, index):
    source = root / 'src' / task
    directory = work / lang
    directory.mkdir(exist_ok=True)
    binary = directory / 'build' / task if lang in compilers else directory / task
    if lang == 'Python':
        command = [sys.executable, source.with_suffix('.py')]
    elif phase == 'run':
        command = [binary]
    elif lang in compilers:
        command = [compilers[lang], 'build', source.with_suffix('.cel')]
    elif lang == 'C++':
        command = ['/usr/bin/clang++','-std=c++17','-O3',source.with_suffix('.cpp'),'-o',binary]
    else:
        flags = ['-C','overflow-checks=yes'] if lang=='RustChecked' else []
        command = ['rustc','-C','opt-level=3',*flags,source.with_suffix('.rs'),'-o',binary]
    start = time.perf_counter_ns()
    output = subprocess.check_output(command,cwd=directory,timeout=30)
    elapsed = (time.perf_counter_ns()-start)/1e6
    if phase=='run' and float(output)!=answers[task]:
        raise ValueError((task,lang,output))
    if index>=0:
        size = '' if lang=='Python' else binary.stat().st_size
        row = [task,lang,phase,index,elapsed,size,answers[task] if phase=='run' else '']
        rows.append(row)
        writer.writerow(row)
        raw.flush()

with tempfile.TemporaryDirectory() as folder, (args.out/'raw.csv').open('w') as raw:
    work = Path(folder)
    writer = csv.writer(raw)
    writer.writerow(['task','language','phase','round','ms','bytes','answer'])
    for phase, rounds in [('build',5),('run',11)]:
        for index in range(-1,rounds):
            rng.shuffle(pairs)
            for task,lang in pairs:
                measure(task,lang,phase,index)
        print(phase,'done',flush=True)
    for index in range(11,51):
        for lang in rng.sample(languages,len(languages)):
            measure('start',lang,'run',index)
    for index in range(-1,3):
        for task in rng.sample(['integer','float','primes'],3):
            measure(task,'Python','run',index)

with (args.out/'summary.csv').open('w') as summary:
    writer = csv.writer(summary)
    writer.writerow(['task','language','median_ms','min_ms','max_ms','build_ms','bytes','result'])
    for task in answers:
        for lang in languages+['Python']:
            samples = [r for r in rows if r[:2]==[task,lang]]
            if not samples:
                continue
            runs = [r[4] for r in samples if r[2]=='run']
            builds = [r[4] for r in samples if r[2]=='build']
            times = [round(x,3) for x in [statistics.median(runs),min(runs),max(runs)]]
            build = round(statistics.median(builds),3) if builds else ''
            row = [task,lang,*times,build,samples[-1][5],answers[task]]
            writer.writerow(row)
            print(*row)
