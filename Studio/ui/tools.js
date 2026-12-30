'use strict'
const snapshots=new Map()
let symbolRequest
function rememberSource(f,text){
 if(!f||text.length>250000)return
 const list=snapshots.get(f.id)||[]
 if(list[0]?.text===text)return
 list.unshift({text,time:new Date().toLocaleTimeString()})
 list.length=Math.min(12,list.length)
 snapshots.set(f.id,list)
 if(snapshots.size>30)snapshots.delete(snapshots.keys().next().value)
}
function foldRange(c,pos){
 const start=pos.line,row=c.getLine(start)
 if(/^\s*\/\//.test(row)){
  if(start&&/^\s*\/\//.test(c.getLine(start-1)))return
  let end=start
  while(end<c.lastLine()&&/^\s*\/\//.test(c.getLine(end+1)))end++
  if(end>start)return {from:{line:start,ch:row.length},to:{line:end,ch:c.getLine(end).length}}
 }
 return CodeMirror.fold.indent(c,pos)
}
function formatSource(c){
 const changes=[]
 for(let i=0;i<=c.lastLine();i++){
  const row=c.getLine(i)
  if(row.includes('"""')||i&&c.getStateAfter(i-1).block)continue
  const tokens=c.getLineTokens(i)
  let line='',before=''
  for(const t of tokens){
   if(t.type==='string'||t.type==='comment')line+=t.string
   else if(t.string==='='&&!/[!<>=]$/.test(before)&&!/[=>]/.test(row[t.end]||'')){
    line=line.trimEnd()+' ='
    if(row[t.end]!==' ')line+=' '
   }else if(t.string===','&&row[t.end]&&!/[\s)\]}]/.test(row[t.end]))line+=', '
   else line+=t.string
   before=t.string
  }
  line=line.replace(/^\s+/,s=>s.replace(/\t/g,'    ')).trimEnd()
  if(line!==row)changes.push({i,row,line})
 }
 c.operation(()=>changes.reverse().forEach(({i,row,line})=>c.replaceRange(line,{line:i,ch:0},{line:i,ch:row.length},'+format')))
}
function symbolRows(f,name){
 const mode=CodeMirror.getMode({},'celer'),state=CodeMirror.startState(mode),hits=[]
 f.text.split(/\r?\n/).forEach((line,n)=>{
  const stream=new CodeMirror.StringStream(line)
  while(!stream.eol()){
   stream.start=stream.pos
   const kind=mode.token(stream,state)
   if(stream.pos===stream.start)stream.next()
   if(kind!=='comment'&&kind!=='string'&&stream.current()===name)
    hits.push({line:n,ch:stream.start,snippet:line.trim()})
  }
 })
 return hits
}
const renameQueue=new Map()
function renameFile(f){
 const plan=renameQueue.get(f.id)
 if(!plan)return
 renameQueue.delete(f.id)
 if(f.doc.getValue()!==plan.text)return notice(tr('Файл изменился'))
 select(f)
 cm.operation(()=>[...plan.hits].reverse().forEach(h=>cm.replaceRange(plan.replacement,h,{line:h.line,ch:h.ch+plan.name.length},'+rename')))
}
function symbols(rows){
 if(!symbolRequest)return
 const {name,replacement}=symbolRequest;symbolRequest=null
 const files=new Map(rows.map(f=>[f.id,{...f,text:f.text.replace(/\r\n/g,'\n')}]))
 for(const f of docs)if(f.name.endsWith('.cel'))files.set(f.id,{...f,text:f.doc.getValue()})
 const items=[]
 for(const f of files.values())for(const h of symbolRows(f,name))
  items.push({...hitRow(f,h.line,h.ch,name.length,h.snippet),f,h})
 if(!replacement||!items.length)return palette('fix',name,items)
 const box=el(document.body,'dialog','renamePlan')
 el(box,'h3','',name+' → '+replacement)
 el(box,'p','',tr('Проверьте совпадения, включая одноимённые переменные.'))
 const list=el(box,'section','')
 for(const item of items){
  const row=el(list,'label','')
  item.check=el(row,'input','');item.check.type='checkbox';item.check.checked=item.f.id===active.id
  el(row,'small','',item.detail+':'+(item.h.ch+1))
  el(row,'code','',item.label)
 }
 const cancel=el(box,'button','',tr('Отмена'))
 const apply=el(box,'button','',tr('Применить'))
 cancel.onclick=()=>box.close()
 box.onclose=()=>box.remove()
 apply.onclick=()=>{
  box.close()
  for(const {check,f,h} of items)if(check.checked){
   if(!renameQueue.has(f.id))renameQueue.set(f.id,{text:f.text,hits:[],name,replacement})
   renameQueue.get(f.id).hits.push(h)
  }
  for(const id of [...renameQueue.keys()]){
   const f=docs.find(d=>d.id===id)
   if(f)renameFile(f);else post('read',id)
  }
 }
 box.showModal()
}
function toolsCommand(cmd,data){
 if(cmd==='sources'){symbols(data);return true}
 if(!active)return false
 if(cmd==='format'){formatSource(cm);return true}
 if(cmd==='bench'){
  if(!busy&&active.name.endsWith('.cel')){
   runTarget=active;busy=true;$('console').hidden=false;$('exit').textContent=tr('Измерение…')
   $('runfile').textContent='Benchmark · '+active.name;$('output').textContent=tr('1 прогрев и 9 запусков')
   post('bench',active.id,{name:active.name,text:cm.getValue(),edits:moduleEdits(active)})
  }
  return true
 }
 if(cmd==='history'){
  const f=active
  palette('fix',tr('История сеанса'),(snapshots.get(f.id)||[]).map(({time,text})=>({label:time,detail:text.slice(0,70),run:()=>cm.replaceRange(text,{line:0,ch:0},{line:cm.lastLine(),ch:cm.getLine(cm.lastLine()).length},'+restore')})))
  return true
 }
 if(cmd==='usages'||cmd==='symbolRename'){
  const word=cm.findWordAt(cm.getCursor()),name=cm.getRange(word.anchor,word.head)
  if(!/^[\p{L}_][\p{L}\p{N}_]*$/u.test(name)||keys.includes(name))return true
  if(cmd==='usages'){symbolRequest={name};post('sources');return true}
  const input=$('newname')
  $('namecaption').textContent=tr('Переименовать совпадения')+' · '+name
  input.value=name;$('namebox').showModal();input.select()
  $('nameform').onsubmit=e=>{
   e.preventDefault()
   if(!/^[\p{L}_][\p{L}\p{N}_]*$/u.test(input.value)||keys.includes(input.value))return
   $('namebox').close();symbolRequest={name,replacement:input.value};post('sources')
  }
  return true
 }
 return false
}
function setupTools(c){
 const tip=el(document.body,'div','paramTip')
 tip.hidden=true
 c.on('cursorActivity',()=>{
  tip.hidden=true
  if(!c.file||c!==cm)return
  const p=c.getCursor(),match=c.getLine(p.line).slice(0,p.ch).match(/([\w.]+)\([^()]*$/)
  if(!match)return
  const signature=c.signatures?.get(match[1])||declarations(c).find(d=>d.kind==='func'&&d.name===match[1])?.signature
  if(!signature)return
  const at=c.cursorCoords(null,'window')
  tip.textContent=signature;tip.hidden=false;tip.style.left=Math.max(4,Math.min(at.left,innerWidth-tip.offsetWidth-10))+'px';tip.style.top=at.top-32+'px'
 })
 c.on('scroll',()=>tip.hidden=true)
 c.on('blur',()=>tip.hidden=true)
 c.on('renderLine',(editor,line,node)=>{
  if(!line.text.includes('0x'))return
  for(const token of node.querySelectorAll('.cm-number')){
   if(/^0x[\da-f]{6}$/i.test(token.textContent))token.style.boxShadow='inset 0 -3px #'+token.textContent.slice(2)
  }
 })
 c.addKeyMap({'Shift-F6':()=>receive('symbolRename'),'Alt-F7':()=>receive('usages'),'Shift-Alt-F':()=>receive('format')})
}

const standardImports={"std.math": ["ceil", "cos", "exp", "floor", "log", "round", "sin", "sqrt", "tan"], "std.fs": ["append", "append_bytes", "copy", "exists", "is_dir", "is_file", "list_dir", "mkdir", "modified", "move", "open", "read", "read_bytes", "read_lines", "read_text", "remove", "rename", "rmdir", "size", "temp_dir", "write", "write_bytes", "write_lines", "write_text"], "std.path": ["absolute", "cwd", "extension", "is_absolute", "join", "name", "normalize", "parent", "relative", "stem", "with_extension"], "std.csv": ["parse", "read", "stringify", "write"], "std.json": ["array", "object", "parse", "read", "stringify", "write"], "std.toml": ["array", "object", "parse", "read", "stringify", "write"], "std.time": ["now", "sleep", "start"], "std.random": ["choice", "float", "int", "seed"], "std.datetime": ["format", "now"], "std.os": ["cwd", "env", "name", "pid"], "std.regex": ["matches", "replace", "search"], "std.color": ["from_hex", "hex", "hsv", "mix", "rgb"], "std.vector": ["add", "cross", "dot", "length", "normalize", "vec2", "vec3", "vec4"], "std.matrix": ["identity", "multiply", "rotation", "scale", "transform", "translate"], "std.log": ["error", "info", "warn"], "std.uuid": ["v4"], "canvas": ["Button", "Circle", "Cube", "Line", "Mesh", "Model", "Music", "Rect", "Sound", "Sprite", "Square", "Text", "Texture", "Window", "box", "button", "camera", "circle", "clear", "clicked", "close", "cube", "delta", "fps", "frame", "height", "image", "key", "line", "mesh", "mouse_down", "mouse_pressed", "mouse_released", "mouse_x", "mouse_y", "pressed", "rect", "released", "rgb", "scroll_x", "scroll_y", "square", "text", "time", "triangle", "triangle3d", "width", "window"]}
