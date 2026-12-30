"""Compare equivalent work and verify every result. Supply the previous and current CLI."""
from pathlib import Path
from subprocess import check_output
from sys import argv
from tempfile import TemporaryDirectory
from time import perf_counter
from statistics import median
import os
old,new=map(lambda x:Path(x).resolve(),argv[1:])
setup="""var data: list[int] = []
for i in range(1000000):
    data.append(i)
var total = 0
"""
manual="""for x in data:
    if x % 2 == 0:
        total += x * 10
print(total)
"""
chain="""print(data.filter(x => x % 2 == 0).map(x => x * 10).sum())
"""
with TemporaryDirectory() as tmp:
    root=Path(tmp)
    env=dict(os.environ,HOME=tmp,LOCALAPPDATA=tmp)
    cmds=[]
    for name,src,exe in [('old',manual,old),('manual',manual,new),('pipeline',chain,new)]:
        path=root/(name+'.cel')
        path.write_text(setup+src)
        start=perf_counter()
        check_output([exe,'build',path],cwd=root,env=env)
        cold=perf_counter()-start
        start=perf_counter()
        check_output([exe,'build',path],cwd=root,env=env)
        print(name,'build ms',round(cold*1000,2),round((perf_counter()-start)*1000,2))
        cmds.append(root/'build'/name)
    samples={p:[] for p in cmds}
    for i in range(-1,12):
        for cmd in cmds[i%3:]+cmds[:i%3]:
            start=perf_counter()
            out=check_output([cmd],cwd=root)
            ms=(perf_counter()-start)*1000
            assert int(out)==2499995000000,out
            if i>=0:samples[cmd].append(ms)
    for p,t in samples.items():print(p.name,round(median(t),3),'ms')
