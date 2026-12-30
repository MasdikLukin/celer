"""python3 benchmarks/0.1.3/compare.py path/to/0.1.2 path/to/0.1.3"""
from pathlib import Path
from statistics import median
from subprocess import check_output, check_call
from tempfile import TemporaryDirectory
from time import perf_counter
import math, sys

old,new = (Path(s).resolve() for s in sys.argv[1:])
# Each kernel consumes the previous result, except independent particles.
kernels = [
("add",10,"p = v.add(p, b)","p += b","x+=2; y+=3;", "x+=2.; y+=3.;","x+=2; y+=3"),
("normalize",10,"p = v.normalize(v.add(p, b))","p = (p+b).normalized()",
 "x+=2;y+=3;double d=sqrt(x*x+y*y);x/=d;y/=d;",
 "x+=2.;y+=3.;let d=(x*x+y*y).sqrt();x/=d;y/=d;",
 "x+=2;y+=3;d=sqrt(x*x+y*y);x/=d;y/=d"),
("dot",10,"total += v.dot(p,b)\n    p = v.add(p,b)","total += p.dot(b)\n    p += b",
 "total+=x*2+y*3;x+=2;y+=3;","total+=x*2.+y*3.;x+=2.;y+=3.;","total+=x*2+y*3;x+=2;y+=3"),
("multiply",1,"m = mat.multiply(m,r)","m = m*r",
 """double a[3][3]={};for(int j=0;j<3;j++)for(int k=0;k<3;k++)for(int h=0;h<3;h++)a[j][k]+=m[j][h]*r[h][k];memcpy(m,a,sizeof a);""",
 """let mut a=[[0.;3];3];for j in 0..3{for k in 0..3{for h in 0..3{a[j][k]+=m[j][h]*r[h][k];}}}m=a;""",
 "m=[[sum(m[j][h]*r[h][k] for h in range(3)) for k in range(3)] for j in range(3)]"),
("particles",1,"p = v.add(v.vec2(float(i),2),b)\n    total += v.dot(p,p)",
 "p = vec2(float(i),2)+b\n    total += p.dot(p)",
 "x=i+2.;y=5.;total+=x*x+y*y;","x=i as f64+2.;y=5.;total+=x*x+y*y;","x=i+2.;y=5.;total+=x*x+y*y"),
("transform",1,"point = mat.transform(r,point)","point = r*point",
 "double t=c*x-s*y;y=s*x+c*y;x=t;","let t=c*x-s*y;y=s*x+c*y;x=t;","x,y=c*x-s*y,s*x+c*y")]
def bench(root, name, count, legacy, native, cpp, rust, py):
    n=count*1000000
    cmds=[]
    for exe,src,id in [(old,legacy,'legacy'),(new,native,'native')]:
        code="""import std.vector as v
import std.matrix as mat
var p = v.vec2(1,2)
let b = v.vec2(2,3)
let r = mat.rotation(0.00001)
var m = mat.identity(3)
var point = v.vec3(1,2,1)
var total = 0.0
"""
        end="point" if name=="transform" else "p"
        result={"multiply":"m[0][0]", "dot":"total","particles":"total"}.get(name,end+"[0]+"+end+"[1]")
        if exe==new:
            code=code[code.index("var p"):].replace("v.","").replace("mat.rotation","mat3.rotate").replace("mat.identity(3)","mat3.identity()")
            result=result.replace(end+"[0]",end+".x").replace(end+"[1]",end+".y").replace("m[0][0]","(m * vec3.RIGHT).x")
        file=root/(id+".cel")
        file.write_text(code+f"for i in range({n}):\n    {src}\nprint({result})\n")
        check_output([exe,"build",file],cwd=root)
        cmds.append([root/"build"/id])
    result={"multiply":"m[0][0]", "dot":"total","particles":"total"}.get(name,"x+y")
    (root/"b.cpp").write_text("""#include <cmath>
#include <cstdio>
#include <cstring>
int main(){double x=1,y=2,total=0,c=cos(.00001),s=sin(.00001);
double m[3][3]={{1,0,0},{0,1,0},{0,0,1}},r[3][3]={{c,-s,0},{s,c,0},{0,0,1}};
"""+"for(int i=0;i<%d;i++){%s}"%(n,cpp)+'printf("%.17g",'+result+');}')
    (root/"b.rs").write_text("""#![allow(unused)]
fn main(){let(mut x,mut y,mut total)=(1_f64,2_f64,0_f64);
let (s,c)=0.00001_f64.sin_cos();let mut m=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]];
let r=[[c,-s,0.],[s,c,0.],[0.,0.,1.]];
"""+"for i in 0..%d{%s}"%(n,rust)+'println!("{}",'+result+');}')
    (root/"b.py").write_text("""from math import sqrt,sin,cos
x,y,total=1.,2.,0.
c,s=cos(.00001),sin(.00001)
m=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]]
r=[[c,-s,0.],[s,c,0.],[0.,0.,1.]]
"""+f"for i in range({n}):\n    {py}\nprint({result})")
    check_call(["clang++","-O3","b.cpp","-o","cpp"],cwd=root)
    check_call(["rustc","-O","b.rs","-o","rs"],cwd=root)
    cmds.extend([[root/"cpp"],[root/"rs"],[sys.executable,root/"b.py"]])
    samples=[[] for _ in cmds]
    reference=None
    for j in range(-1,5):
        for i in [(k+j)%5 for k in range(5)]:
            if i==4 and j>=3:continue
            start=perf_counter()
            value=float(check_output(cmds[i],cwd=root))
            elapsed=(perf_counter()-start)*1000
            if reference is None:reference=value
            assert math.isclose(reference,value,rel_tol=1e-8,abs_tol=1e-8),(name,reference,value)
            if j>=0:samples[i].append(elapsed)
    print(name,n,*(round(median(s),3) for s in samples),flush=True)
with TemporaryDirectory() as folder:
    for kernel in kernels:bench(Path(folder),*kernel)
