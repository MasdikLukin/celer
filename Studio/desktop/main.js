'use strict'
const {app,BrowserWindow,ipcMain,dialog,shell,Menu}=require('electron')
const fs=require('node:fs'),p=require('node:path'),os=require('node:os'),{spawn}=require('node:child_process')
const win=process.platform==='win32', suffix=win?'.exe':''
const home=p.resolve(__dirname,'..'),cli=p.join(home,'compiler','celer'+suffix)
const examples=p.join(home,'examples'),ui=p.join(__dirname,'ui')
let main,root,initial,dirty=false,job,parent,settings,config
const files=new Map()
const unix=s=>s.split(p.sep).join('/')
const safe=name=>name&&name!=='.'&&name!=='..'&&!/[\\/:*?"<>|\x00-\x1f]/.test(name)
function save(){fs.writeFileSync(config,JSON.stringify(settings))}
function send(cmd,data=null){
 if(!main.isDestroyed())return main.webContents.executeJavaScript('receive('+JSON.stringify(cmd)+','+JSON.stringify(data)+')').catch(console.error)
}
function lock(w){
 w.webContents.setWindowOpenHandler(()=>({action:'deny'}))
 w.webContents.on('will-navigate',event=>event.preventDefault())
}
function confirm(){return !dirty||dialog.showMessageBoxSync(main,{message:'Discard unsaved changes?',buttons:['Cancel','Discard'],cancelId:0})===1}
function show(dir,file){
 if(!confirm())return
 dirty=false;root=dir&&fs.realpathSync(dir);initial=file;files.clear()
 if(root&&root!==examples){settings.recent=[root,...settings.recent.filter(x=>x!==root)].slice(0,20);save()}
 main.loadFile(p.join(ui,root?'index.html':'welcome.html'))
}
function history(){send('history',{...settings,parent})}
function scan(){
 const list=[]
 function walk(folder){
  for(const e of fs.readdirSync(folder,{withFileTypes:true})){
   if(e.isSymbolicLink()||e.name.startsWith('.')||['node_modules','build','target','.git'].includes(e.name))continue
   const path=p.join(folder,e.name),id=unix(p.relative(root,path))
   if(!e.isDirectory()&&!e.isFile())continue
   files.set(id,path);list.push({path:id,dir:e.isDirectory()?'1':'0',id})
   if(e.isDirectory())walk(path)
  }
 }
 walk(root)
 const manifest=files.get('celer.toml')
 const entry=(manifest&&fs.readFileSync(manifest,'utf8').match(/^\s*entry\s*=\s*"([^"]+)"/m)?.[1])||(files.has('src/main.cel')?'src/main.cel':'main.cel')
 send('tree',{name:p.basename(root),root:unix(root),entry,list,initial})
 initial=null
}
function read(id){
 const file=files.get(id)
 if(!file||fs.statSync(file).size>4000000)throw Error('File unavailable or too large')
 const text=fs.readFileSync(file,'utf8')
 if(text.includes('\0'))throw Error('Binary file')
 return {id,path:unix(file),name:p.basename(file),text}
}
function exec(program,args,cwd,mode,env={}){
 return new Promise((resolve,reject)=>{
  const child=spawn(program,args,{cwd,windowsHide:true,env:{...process.env,...env}})
  if(mode!=='analyze')job=child
  let output='',size=0
  for(const stream of [child.stdout,child.stderr]){
   stream.setEncoding('utf8')
   stream.on('data',s=>{
    size+=s.length
    if(size>2097152){child.kill();return}
    output+=s
    if(mode==='interactive'&&output.includes('\0')){
     const n=output.lastIndexOf('\0');send('prompt',output.slice(0,n));output=output.slice(n+1)
    }
   })
  }
  child.stdin.on('error',()=>{})
  child.once('error',reject)
  child.once('close',code=>{
   if(child===job)job=null
   resolve({status:code??130,output:size>2097152?'Output limit exceeded':output})
  })
 })
}
async function compile(m){
 const analysis=m.cmd==='analyze', origin=files.get(analysis?m.file:m.id)
 if(job&&!analysis)return
 const dir=fs.mkdtempSync(p.join(os.tmpdir(),'celer-'))
 try{
  const out=p.join(dir,'snapshot.cel'),overlay=p.join(dir,'edits')
  const edits=JSON.parse(m.edits||'{}')
  fs.writeFileSync(out,m.text??edits[m.id]??read(m.id).text)
  const action=({analyze:'analyze',tests:'test',bench:'bench',exportProject:'export'})[m.cmd]||'build'
  const args=[action,out]
  if(action==='test'&&+m.line>0)args.push('--line',String(+m.line))
  let destination
  if(action==='export'){
   if(!['windows','linux'].includes(m.platform))throw Error('macOS export requires a Mac')
   destination=dialog.showOpenDialogSync(main,{properties:['openDirectory','createDirectory']})?.[0]
   if(!destination)return
   send('exportStarted',m.platform);args.push(m.platform)
  }
  if(origin){
   args.push('--snapshot',origin,overlay)
   let base=p.dirname(origin)
   while(p.basename(base)!=='src'&&base!==p.dirname(base))base=p.dirname(base)
   if(p.basename(base)!=='src')base=p.dirname(origin)
   for(const [id,text] of Object.entries(edits)){
    const file=files.get(id)
    if(!file||!file.startsWith(base+p.sep)||!file.endsWith('.cel'))continue
    const dst=p.join(overlay,p.relative(base,file))
    fs.mkdirSync(p.dirname(dst),{recursive:true});fs.writeFileSync(dst,text)
   }
  }
  let r=await exec(cli,args,dir,action)
  if(analysis)return send('analysis',{id:m.id,output:r.output})
  r.output=r.output.replaceAll('snapshot.cel:',(m.name||'main.cel')+':')
  r.buildFailed=!!r.status
  if(!r.status&&action==='build'){
   r=await exec(p.join(dir,'build','snapshot'+suffix),[],dir,'interactive',{CELER_STUDIO_INPUT:'1',CELER_ASSETS:origin?p.dirname(origin):root})
  }else if(!r.status&&action==='export'){
   const folder=p.join(destination,p.basename(root)+'-'+m.platform)
   fs.mkdirSync(folder)
   fs.mkdirSync(p.join(folder,'src'))
   const ext=m.platform==='windows'?'.exe':''
   fs.copyFileSync(p.join(dir,'build',m.platform,'snapshot'+ext),p.join(folder,p.basename(root)+ext))
   for(const [base,to] of [[root,folder],[p.dirname(origin),p.join(folder,'src')]]){
    const assets=p.join(base,'assets')
    if(fs.existsSync(assets))fs.cpSync(assets,p.join(to,'assets'),{recursive:true,filter:x=>!fs.lstatSync(x).isSymbolicLink()&&!x.endsWith('.cel')})
   }
   r.output=folder
  }
  send('result',r)
 }catch(e){send(analysis?'analysis':'result',{id:m.id,status:1,output:e.message})}
 finally{fs.rmSync(dir,{recursive:true,force:true})}
}
async function handle(m){
 const {cmd,id}=m
 const file=files.get(id)
 switch(cmd){
 case 'ready':send('language',settings.lang);return root?scan():history()
 case 'language':settings.lang=id;save();return
 case 'home':return show()
 case 'recent':if(settings.recent.includes(id))show(id);return
 case 'forget':settings.recent=settings.recent.filter(x=>x!==id);save();return history()
 case 'pin':settings.pins=settings.pins.includes(id)?settings.pins.filter(x=>x!==id):[id,...settings.pins];save();return history()
 case 'dirty':dirty=id==='true';return
 case 'sample':{
  const path=p.resolve(examples,id+'.cel')
  if(path.startsWith(examples+p.sep)&&fs.existsSync(path))show(examples,unix(p.relative(examples,path)))
  return
 }
 case 'refresh':return scan()
 case 'browse':case 'open':case 'folder':{
  const path=dialog.showOpenDialogSync(main,{properties:[cmd==='open'?'openFile':'openDirectory']})?.[0]
  if(!path)return
  if(cmd==='browse'){parent=path;return send('location',path)}
  return cmd==='open'?show(p.dirname(path),p.basename(path)):show(path)
 }
 case 'create':{
  if(!safe(id))throw Error('Invalid project name')
  const path=p.join(parent,id)
  fs.mkdirSync(path);fs.mkdirSync(p.join(path,'src'))
  const entry=m.kind==='library'?'lib.cel':m.kind==='play'?'play.cel':'main.cel'
  fs.writeFileSync(p.join(path,'celer.toml'),'[package]\nname = "'+id+'"\nversion = "0.1.0"\n[build]\nentry = "src/'+entry+'"\n')
  const dst=p.join(path,'src',entry)
  if(['canvas','scene'].includes(m.kind))fs.copyFileSync(p.join(examples,m.kind==='scene'?'stage3d.cel':'motion.cel'),dst)
  else fs.writeFileSync(dst,m.hello==='true'?'print("Hello, Celer!")\n':'')
  return show(path)
 }
 case 'read':return send('file',read(id))
 case 'auto':case 'save':case 'as':{
  let target=file
  if(cmd==='auto'&&!target)return
  if(!target||cmd==='as')target=dialog.showSaveDialogSync(main,{defaultPath:p.join(root,m.name)})
  if(!target)return
  fs.writeFileSync(target,m.text)
  const key=unix(p.relative(root,target))
  files.set(key,target);send('saved',{...read(key),old:id});if(target!==file)scan();return
 }
 case 'rename':case 'mkfile':case 'mkdir':{
  if(!safe(m.name))throw Error('Invalid file name')
  const to=p.join(cmd==='rename'?p.dirname(file):file||root,m.name)
  if(fs.existsSync(to))throw Error('Already exists')
  if(cmd==='rename'){
   fs.renameSync(file,to);const changes={}
   for(const [k,path] of files)if(path===file||path.startsWith(file+p.sep)){
    const dest=to+path.slice(file.length);files.set(k,dest);changes[k]=unix(dest)
   }
   send('paths',changes)
  }else if(cmd==='mkdir')fs.mkdirSync(to)
  else fs.writeFileSync(to,'',{flag:'wx'})
  scan();return
 }
 case 'trash':if(file&&dialog.showMessageBoxSync(main,{message:'Move to trash?\n'+file,buttons:['Cancel','Move'],cancelId:0})===1){
  await shell.trashItem(file);const changes={}
  for(const [k,path] of files)if(path===file||path.startsWith(file+p.sep)){files.delete(k);changes[k]=null}
  send('paths',changes);scan()
 }return
 case 'reveal':return shell.showItemInFolder(file||root||id)
 case 'maximize':return main.isMaximized()?main.unmaximize():main.maximize()
 case 'analyze':case 'run':case 'bench':case 'tests':case 'exportProject':return compile(m)
 case 'stop':job?.kill();return
 case 'stdin':job?.stdin.write(m.text+'\n');return
 case 'sources':{
  const rows=[]
  for(const [id,f] of files)if(f.endsWith('.cel')&&fs.existsSync(f))rows.push(read(id))
  return send('sources',rows)
 }
 case 'search':{
  const rows=[],skip=new Set(m.skip.split(','))
  for(const [id,f] of files){
   if(skip.has(id)||!/\.(cel|md|txt|toml)$/i.test(f))continue
   const lines=read(id).text.split('\n')
   for(let i=0;i<lines.length&&rows.length<200;i++){
    const ch=lines[i].toLowerCase().indexOf(m.query.toLowerCase())
    if(ch>=0)rows.push({id,line:i,ch,length:m.query.length,snippet:lines[i].slice(Math.max(0,ch-40),ch+100)})
   }
   if(rows.length===200)break
  }
  return send('hits',{id,rows})
 }
 case 'documentation':{
  const w=new BrowserWindow({width:1100,height:800,webPreferences:{sandbox:true}})
  lock(w);w.removeMenu()
  await w.loadFile(p.join(__dirname,'docs','index.html'))
  return w.webContents.executeJavaScript('openStudioDocs('+JSON.stringify(m)+','+JSON.stringify(settings.lang)+')')
 }
 }
}
app.whenReady().then(()=>{
 config=p.join(app.getPath('userData'),'preferences.json');parent=app.getPath('documents')
 try{settings=JSON.parse(fs.readFileSync(config,'utf8'))}catch{settings={recent:[],pins:[],lang:'en'}}
 main=new BrowserWindow({width:1280,height:840,minWidth:850,minHeight:580,backgroundColor:'#191921',webPreferences:{preload:p.join(__dirname,'preload.js'),sandbox:true,contextIsolation:true,nodeIntegration:false}})
 lock(main)
 main.on('close',e=>{if(!confirm())e.preventDefault();else job?.kill()})
 const menu=(label,commands)=>({label,submenu:commands.map(([label,cmd,accelerator])=>({label,accelerator,click:()=>send(cmd)}))})
 Menu.setApplicationMenu(Menu.buildFromTemplate([
  menu('File',[['Projects','home'],['Open','open','Ctrl+O'],['Folder','folder'],['New','new','Ctrl+N'],['Save','save','Ctrl+S'],['Save as','as','Ctrl+Shift+S'],['Export','export']]),
  {role:'editMenu'},menu('Celer',[['Run','run','Ctrl+Enter'],['Tests','tests','Ctrl+Shift+T'],['Benchmark','bench'],['Format','format'],['Documentation','docs']])
 ]))
 ipcMain.on('studio',(e,m)=>{if(e.sender===main.webContents&&e.senderFrame===main.webContents.mainFrame)handle(m).catch(err=>send('error',err.message))})
 show()
})
app.on('window-all-closed',()=>app.quit())
