"""Build the file:// edition from localized guides and the compiler's actual API."""
import json, re, shutil, subprocess, tempfile, zipfile
from pathlib import Path

docs=Path(__file__).resolve().parents[1]
root=docs.parent
site=docs/'site'
samples=root/'Studio/examples'
cli=root/'target/release/celer'
pages={}
groups=[]
def tri(s):
    t=s.split('|')
    if len(t)==1: return t*3
    assert len(t)==3,s
    return t
def block(kind,*args):
    page['blocks'].append([kind,*args])
def code(source,name='main.cel',mode='cel'):
    source=source.strip()
    output=''
    if mode in ('cel','check'):
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)/name
            path.write_text(source+'\n')
            action='check' if mode=='check' or 'canvas' in source else 'run'
            proc=subprocess.run([cli,action,path],cwd=folder,capture_output=True,text=True,timeout=45)
            if proc.returncode:raise RuntimeError(slug+' '+proc.stderr)
            if action=='run':output=proc.stdout.rstrip()
    block('code',name,source,output)
def rows(path):
    return (root/path).read_text().strip().splitlines()
api={'canvas':rows('canvas/api.txt')}
api["math"]=[n+"(x:float) float" for n in "sqrt sin cos tan floor ceil round exp log".split()]
for line in rows('compiler/io/api.txt')+rows('compiler/src/standard.txt'):
    m,s=line.split(' ',1)
    api.setdefault(m,[]).append(s.replace('=comma','=","').replace('=r,','="r",'))
api['methods']=[]
for line in rows('canvas/methods.txt'):
    owners,s=line.split(' ',1)
    api['methods'].append(owners.replace(',',', ')+'  ·  '+s.replace('=smooth','="smooth"').replace('=nan',''))
api['methods'].append('Button  ·  onClick(handler:func) void')
api['fields']=[]
for line in rows('canvas/objects.txt'):
    name,*fields=line.split()
    if fields:api['fields'].append(name+'  ·  '+', '.join(x if ':' in x else x+':float' for x in fields))
lines=iter((docs/'manual/guides.txt').read_text().splitlines())
for line in lines:
    if not line.strip():continue
    if line.startswith('@ '):
        groups.append(tri(line[2:]))
    elif line.startswith('# '):
        slug,title=line[2:].split(' ',1)
        assert slug not in pages
        page=pages[slug]=dict(title=tri(title),group=len(groups)-1,blocks=[])
    elif line.startswith('## '):block('h',tri(line[3:]))
    elif line.startswith('! '):block('note',tri(line[2:]))
    elif line.startswith('> '):block('api',*line[2:].split())
    elif line.startswith('+ '):block('extra',line[2:])
    elif line.startswith('= '):
        fn=line[2:]+'.cel'
        code((samples/fn).read_text(),fn)
    elif line.startswith('~~~'):
        name,mode=(line[3:] or 'main.cel cel').split()
        body=[]
        for row in lines:
            if row=='~~~':break
            body.append(row)
        code('\n'.join(body),name,mode)
    else:block('p',tri(line))
for name in ['EmberTrail2D','SkyRelay3D']:
    game=root/'example_games'/name
    shutil.copyfile(game/'preview.png',site/(name+'.png'))
    with zipfile.ZipFile(site/(name+'.zip'),'w',zipfile.ZIP_DEFLATED) as z:
        for f in [game/'celer.toml',game/'celer.lock',*(game/'assets').rglob('*'),*(game/'src').rglob('*.cel')]:
            if f.is_file() and not f.name.startswith('.'):z.write(f,name+'/'+str(f.relative_to(game)))
shutil.copyfile(docs/'canvas-preview.png',site/'counter.png')
with zipfile.ZipFile(site/'Canvas.zip','w',zipfile.ZIP_DEFLATED) as z:
    for stem in ['particles','bouncing_balls','solar_system','cube3d','poster','counter','motion','orbit','stage3d','prism','sound']:
        z.write(samples/(stem+'.cel'),'Canvas/'+stem+'.cel')
    for f in (samples/'assets').glob('*'):
        if not f.name.startswith('.'):z.write(f,'Canvas/assets/'+f.name)
with zipfile.ZipFile(site/'Route.zip','w',zipfile.ZIP_DEFLATED) as z:
    for f in [samples/'celer.toml',*(samples/'src').glob('*.cel')]:
        z.write(f,'Route/'+str(f.relative_to(samples)))
with tempfile.TemporaryDirectory() as tmp:
    for b in pages["modules"]["blocks"]:
        if b[0]=="code":(Path(tmp)/b[1]).write_text(b[2]+"\n")
    value=subprocess.check_output([cli,"run","main.cel"],cwd=tmp,text=True).strip()
    assert float(value)==5
    b=next(b for b in pages["modules"]["blocks"] if b[0]=="code" and b[1]=="main.cel")
    b[3]=value
version=subprocess.check_output([cli,'version'],text=True).strip().split()[-1]
data=dict(groups=groups,pages=pages,api=api,version=version)
(site/'content.js').write_text('const DOCS='+json.dumps(data,ensure_ascii=False,indent=1)+';\n')
print(len(pages),'pages,',sum(len(x) for x in api.values()),'API rows')
with zipfile.ZipFile(docs/'Celer-Docs.zip','w',zipfile.ZIP_DEFLATED) as z:
    for path in [docs/'index.html',*sorted(site.iterdir())]:
        if path.is_file() and not path.name.startswith('.'):z.write(path,path.relative_to(docs))
