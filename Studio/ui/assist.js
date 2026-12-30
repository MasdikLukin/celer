'use strict'
let analysisID=0
const declaration=/^(\s*)(var|let|const|for)\s+([\p{L}_][\p{L}\p{N}_]*)(?:\s*:\s*(\w+(?:\[[\w?, \t\[\]]+\])?\??))?/u
const unpackDeclaration=/^\s*(var|let)\s+([\p{L}_][\p{L}\p{N}_]*(?:\s*,\s*[\p{L}_][\p{L}\p{N}_]*)+)\s*=/u
const shortDecl=/^(\s*)([\p{L}_][\p{L}\p{N}_]*(?:\s*,\s*[\p{L}_][\p{L}\p{N}_]*)*)\s*:=/u
function inferredAt(c,l){
 return c.sources?.get(l)===l.text?c.inferred?.get(l):undefined
}
function declarations(c){
 if(c.declared)return c.declared
 const rows=[]
 c.eachLine(l=>{
  const record=/^(struct|enum)\s+([\p{L}_][\p{L}\p{N}_]*)\s*:/u.exec(l.text)
  if(record){
   rows.push({name:record[2],type:record[2],kind:record[1],line:c.getLineNumber(l),ch:l.text.indexOf(record[2],record[1].length)})
   return
  }
  const fn=/^\s*(?:mut\s+)?func\s+([\p{L}_][\p{L}\p{N}_]*)\s*\((.*)\)\s*(?:->\s*(\w+(?:\[[\w?, \t\[\]]+\])?\??))?\s*[:=]/u.exec(l.text)
  if(fn){
   const line=c.getLineNumber(l),ch=l.text.indexOf(fn[1],l.text.indexOf('func')+4)
   if(c.getTokenTypeAt({line,ch:ch+1})==='comment')return
   const signature=fn[0].trim().replace(/^(mut )?func /,'').slice(0,-1).trim()
   const inferred=inferredAt(c,l)
   rows.push({name:fn[1],line,ch,kind:'func',type:fn[3]||inferred,signature:signature+(inferred?' -> '+inferred:'')})
   const start=l.text.indexOf('(')+1
   for(const p of fn[2].matchAll(/(?:^|,)\s*([\p{L}_][\p{L}\p{N}_]*)\s*:\s*(\w+(?:\[[\w?, \t\[\]]+\])?\??)/gu)){
    rows.push({line,ch:start+p.index+p[0].indexOf(p[1]),name:p[1],kind:'param',type:p[2]})
   }
   return
  }
  const short=shortDecl.exec(l.text)
  const index=/^\s*repeat\s+.+\s+as\s+([\p{L}_][\p{L}\p{N}_]*)\s*:/u.exec(l.text)
  if(short||index){
   const line=c.getLineNumber(l)
   if(['comment','string'].includes(c.getTokenTypeAt({line,ch:l.text.search(/\S/)+1})))return
   if(index)rows.push({name:index[1],kind:'for',type:'int',line,ch:index[0].lastIndexOf(index[1])})
   else for(const t of short[2].matchAll(/[\p{L}_][\p{L}\p{N}_]*/gu)){
    const name=t[0]
    if(name!=='_')rows.push({name,line,ch:short[1].length+t.index,kind:'var',type:inferredAt(c,l)&&(c.unpacked?.get(l)?.get(name)||inferredAt(c,l))})
   }
   return
  }
  const m=declaration.exec(l.text)
  if(!m)return
  const line=c.getLineNumber(l),ch=m[0].indexOf(m[3],m[1].length+m[2].length)
  if(['comment','string'].includes(c.getTokenTypeAt({line,ch:ch+1})))return
  const unpack=unpackDeclaration.exec(l.text)
  if(unpack){
   for(const token of unpack[2].matchAll(/[\p{L}_][\p{L}\p{N}_]*/gu)){
    const name=token[0]
    if(name!=='_')rows.push({line,ch:ch+token.index,name,kind:m[2],type:inferredAt(c,l)&&c.unpacked?.get(l)?.get(name)})
   }
  }else rows.push({line,ch,name:m[3],kind:m[2],type:m[4]||inferredAt(c,l)})
 })
 c.declared=rows
 return rows
}
function visibleDeclarations(c,line){
 const vars=declarations(c).filter(d=>d.line<line||['func','struct','enum'].includes(d.kind)||(d.kind==='param'&&d.line===line))
 const seen=new Set()
 return vars.reverse().filter(d=>{
  if(seen.has(d.name))return false
  const col=n=>CodeMirror.countColumn(c.getLine(n),null,4)
  const min=col(d.line)+(['for','param'].includes(d.kind)?1:0)
  if(min)for(let n=d.line+1;n<=line;n++){
   if((n===line||c.getLine(n).trim())&&!c.getLine(n).trimStart().startsWith('//')&&col(n)<min)return false
  }
  seen.add(d.name)
  return true
 })
}
function issueText(issue){
 return (issue.code?issue.code+' · ':'')+diagnostic(issue.message)+(issue.hint?'\n'+diagnostic(issue.hint):'')
}
function showIssue(){
 const error=cm.issue||cm.warning
 $('issue').classList.toggle('warning',!!error&&!cm.issue)
 $('issue').hidden=!error
 $('issue').textContent=error?'⚠  '+(error.line+1)+' · '+issueText(error).split('\n')[0]:''
 $('issue').title=error?issueText(error)+' · ⌥Enter':''
}
function moduleEdits(file){
 return JSON.stringify(Object.fromEntries(docs.filter(f=>f!==file&&f.path&&f.name.endsWith('.cel')&&dirty(f)).map(f=>[f.id,f.doc.getValue()])))
}
function checkLater(c){
 for(const mark of c.additionalIssues||[])mark.clear()
 c.additionalIssues=[]
 clearTimeout(c.checkTimer)
 c.ticket=String(++analysisID)
 if(c.importFile!==c.file){c.importFile=c.file;c.imports=new Map();c.signatures=new Map()}
 c.declared=null
 c.issue=c.warning=null
 c.underline?.clear()
 // Retain types of unchanged lines while the next compiler response is pending.
 c.inferred??=new WeakMap()
 c.calls=new Map()
 c.importedHelp=new Map()
 if(cm===c)showIssue()
 if(!c.file?.name.endsWith('.cel'))return
 c.checkTimer=setTimeout(()=>post('analyze',c.ticket,{text:c.getValue(),file:c.file.id,edits:moduleEdits(c.file)}),280)
}
function applyAnalysis({id,output}){
 const c=views().find(v=>v.ticket===id)
 if(!c)return
 c.declared=null
 c.imports=new Map()
 c.signatures=new Map()
 c.builtinMembers=new Map()
 c.inferred=new WeakMap()
 c.unpacked=new WeakMap()
 c.sources=new WeakMap()
 if(c.getDoc().hasTests)c.clearGutter('testGutter')
 c.getDoc().hasTests=false
 const definitions=new Map()
 const rows=output.split('\n')
 const detail=rows.find(row=>row.startsWith('@detail\t'))?.split('\t')
 for(const row of rows){
  if(row.startsWith('@issue\t')){
   const m=/^@issue\t(\d+):(\d+): (E\d+).*? · (.*)/.exec(row)
   if(m){
    const line=+m[1]-1,ch=[...c.getLine(line)].slice(0,+m[2]-1).join('').length
    const tok=c.getTokenAt({line,ch})
    ;(c.additionalIssues??=[]).push(c.markText({line,ch:tok.start},{line,ch:tok.end},{className:'problem',title:m[3]+' · '+diagnostic(m[4])}))
   }
   continue
  }
  if(row.startsWith('@detail\t'))continue
  if(!row)continue
  if(row.startsWith('@test\t')){
   const [,n,name]=row.split('\t')
   const button=document.createElement('button')
   button.type='button';button.className='testCase';button.textContent='▶'
   button.title=tr('Запустить тест')+' · '+name
   button.onclick=e=>{
    e.stopPropagation()
    if(!busy&&c.ticket===id){c.focus();startRun(+n)}
   }
   c.getDoc().hasTests=true
   c.setGutterMarker(+n-1,'testGutter',button)
   continue
  }
  if(row.startsWith('@object\t')){
   const [owner,...fields]=row.slice(8).split(' ')
   c.builtinMembers.set(owner,fields.map(field=>({text:field.split(':')[0],displayText:field.includes(':')?field:field+':float'})))
   continue
  }
  if(row.startsWith('@method\t')){
   const sig=row.slice(8),dot=sig.indexOf('.')
   const owner=sig.slice(0,dot),text=sig.slice(dot+1,sig.indexOf('('))
   const members=c.builtinMembers.get(owner)
   const displayText=sig.slice(dot+1).replaceAll(',',', ').replaceAll('=nan','')
   const previous=members?.find(m=>m.text===text)
   if(previous){
    previous.displayText=previous.displayText.replace(/value:[^)]+/, 'value:str | int | float | bool | '+owner)
    if(text==='write_bytes')previous.displayText='write_bytes(data:list[u8] | list[int]) void'
    continue
   }
   members?.push({text,displayText,
    hint(view,data){
     const call=!view.getLine(data.to.line).slice(data.to.ch).startsWith('(')
     view.replaceRange(text+(call?'()':''),data.from,data.to,'complete')
     if(call&&!sig.includes('()'))view.setCursor(data.from.line,data.from.ch+text.length+1)
    }})
   continue
  }
  if(row.startsWith('@signature\t')){
   const [,key,signature]=row.split('\t')
   c.signatures.set(key,signature)
   continue
  }
  if(row.startsWith('@import\t')){
   const [,key,origin]=row.split('\t')
   c.imports.set(key,origin)
   continue
  }
  if(row.startsWith('@definition\t')){
   const [,target,path,line,header,...comments]=row.split('\t')
   definitions.set(+target,{signature:'func '+header,comment:comments.join('\n'),source:path+' · '+line})
   continue
  }
  if(row.startsWith('@use\t')||row.startsWith('@call\t')){
   const [,line,col,target]=row.split('\t').map(Number)
   const end=[...c.getLine(line-1)].slice(0,col-1).join('').trimEnd().length
   const key=(line-1)+':'+end
   if(row.startsWith('@use'))c.importedHelp.set(key,definitions.get(target))
   else c.calls.set(key,target-1)
   continue
  }
  const warning=/^(\d+):\d+: W0001 · (.*)$/.exec(row)
  if(warning){c.warning={line:+warning[1]-1,message:warning[2]};continue}
  const error=/^(\d+):(\d+): (E\d{4}) · (.*)$/.exec(row)
  if(error){
   const line=Math.min(+error[1]-1,c.lastLine()),s=c.getLine(line)
   const ch=[...s].slice(0,error[2]-1).join('').length
   const token=c.getTokenAt({line,ch})
   const offset=i=>[...s].slice(0,i).join('').length
   const start=detail?offset(+detail[1]):Math.max(0,Math.min(token.start,s.length-1))
   const end=detail?offset(+detail[2]):Math.max(start+1,token.end)
   c.issue={line,ch,start,end,code:error[3],message:error[4],replacement:detail?.[3],hint:detail?.[4]}
   const left=start===end?Math.max(0,Math.min(start,s.length-1)):start
   c.underline=c.markText({line,ch:left},{line,ch:Math.max(left+1,end)},{className:'problem',title:issueText(c.issue)})
  }else{
   const [n,name,type]=row.split('\t'),l=c.getLineHandle(+n-1)
   if(!l)continue
   c.sources.set(l,l.text)
   const label=({i64:'int',u64:'uint',f64:'float'})[type]||type
   if(/^\s*func\s/.test(l.text)&&!/\)\s*->/.test(l.text))c.inferred.set(l,label)
   const d=declaration.exec(l.text)
   if(unpackDeclaration.test(l.text)||shortDecl.test(l.text)){
    if(!c.unpacked.has(l))c.unpacked.set(l,new Map())
    const fields=c.unpacked.get(l)
    fields.set(name,label)
    c.inferred.set(l,[...fields.values()].join(', '))
   }else if(d&&d[3]===name&&!d[4])c.inferred.set(l,label)
  }
 }
 // Type labels are CSS decorations and never enter the document or undo stack.
 const {from,to}=c.getViewport()
 for(let line=from;line<to;line++){
  const l=c.getLineHandle(line),node=c.rendered.get(l)
  if(node)decorate(c,l,node)
 }
 if(c===cm)showIssue()
}
function decorate(c,l,node){
 c.rendered.set(l,node)
 const type=inferredAt(c,l)
 if(type)node.dataset.inferred=type
 else delete node.dataset.inferred
}
function wordAt(c,p){
 const token=c.getTokenAt(p)
 if(['string','comment'].includes(token.type))return
 const w=c.findWordAt(p)
 const name=c.getRange(w.anchor,w.head)
 const target=c.calls?.get(p.line+':'+w.head.ch)
 if(target!==undefined)return declarations(c).find(d=>d.kind==='func'&&d.line===target&&d.name===name)
 return declarations(c).find(d=>d.name===name&&d.line===p.line)||visibleDeclarations(c,p.line).find(d=>d.name===name)
}
function quickFix(){
 const issue=cm.issue
 if(!issue&&cm.warning){jump(active.id,{line:cm.warning.line,ch:0});return notice(diagnostic(cm.warning.message))}
 if(!issue)return notice(tr('Нет ошибок для исправления'))
 const {line,ch,message}=issue,s=cm.getLine(line),items=[]
 const edit=(label,n,start,end,value)=>items.push({label,run:()=>cm.replaceRange(value,{line:n,ch:start},{line:n,ch:end},'+fix')})
 const m=declaration.exec(s),vars=visibleDeclarations(cm,line).filter(d=>d.kind!=='func')
 const unknown=message.match(/^Неизвестное имя (.+)$/)?.[1]
 if(issue.replacement){
  const label=issue.start===issue.end?tr('Вставить символ'):tr('Заменить на')
  edit(label+' '+issue.replacement,line,issue.start,issue.end,issue.replacement)
 }
 if(unknown){
  for(const mod of Object.keys(standardImports))if(standardImports[mod].includes(unknown))
   edit('from '+mod+' import '+unknown,0,0,0,'from '+mod+' import '+unknown+'\n')
  const end=s.slice(0,ch).trimEnd().length
  if(s.slice(ch).trimStart().startsWith('='))edit(tr('Объявить var ')+unknown,line,end-unknown.length,end-unknown.length,'var ')
 }
 if(message.startsWith('Нельзя изменить ')){
  const d=vars.find(d=>message==='Нельзя изменить '+d.name)
  if(d){const i=cm.getLine(d.line).indexOf(d.kind);edit(tr('Сделать ')+d.name+tr(' изменяемой'),d.line,i,i+d.kind.length,'var')}
 }
 if(m&&message.includes('уже объявлена')&&/^\s*=/.test(s.slice(m[0].length))&&vars.some(d=>d.name===m[3]&&d.kind==='var'))
  edit(tr('Присвоить новое значение'),line,m[1].length,m[0].length,m[3])
 if(m&&m[4]&&s.includes('=')&&/^(Нельзя преобразовать|Неизвестный тип)/.test(message))edit(tr('Вывести тип автоматически'),line,s.indexOf(':'),m[0].length,'')
 if(!issue.replacement&&message==='Ожидается )')edit(tr('Добавить )'),line,ch,ch,')')
 if(message.startsWith('const требует'))edit(tr('Заменить const на let'),line,s.indexOf('const'),s.indexOf('const')+5,'let')
 jump(active.id,{line,ch:issue.start})
 if(items.length)palette('fix',issueText(issue),items)
 else notice(issueText(issue)+(issue.hint?'':tr(' · Нет автоматического исправления')))
}
function animateSelection(c){
 const display=c.display,layer=display.selectionDiv
 // CodeMirror replaces its rectangles on every redraw. Keep the animation
 // independent of their lifetime and in document coordinates while scrolling.
 const overlay=document.createElement('div')
 overlay.className='selectionMotion'
 overlay.setAttribute('aria-hidden','true')
 overlay.hidden=true
 layer.after(overlay)
 const bands=Array.from({length:3},()=>el(overlay,'div','CodeMirror-selected'))
 let pending,frame,flight,left,right
 function reset(){
  if(frame)cancelAnimationFrame(frame)
  frame=flight=pending=null
  overlay.hidden=true
  layer.style.visibility=''
 }
 function geometry(backwards){
  const boxes=Array.from(layer.children,({style:s})=>{
   const x=parseFloat(s.left),y=parseFloat(s.top)+display.viewOffset
   return {x,y,end:x+parseFloat(s.width),h:parseFloat(s.height)}
  }).sort((a,b)=>a.y-b.y)
  if(!boxes.length)return
  // Disjoint bidirectional runs need CodeMirror's own renderer.
  if(boxes.some((b,i)=>i&&b.y<boxes[i-1].y+boxes[i-1].h))return
  const first=boxes[0],last=boxes.at(-1)
  if(first!==last){left=last.x;right=first.end}
  const start={x:first.x,y:first.y,h:first.h},end={x:last.end,y:last.y,h:last.h}
  return backwards?{anchor:end,head:start}:{anchor:start,head:end}
 }
 function band(i,x,y,end,bottom){
  const node=bands[i]
  // Adjacent bands must share the same device-pixel boundary.
  const scale=window.devicePixelRatio
  y=Math.round(y*scale)/scale
  bottom=Math.round(bottom*scale)/scale
  if(end<=x||bottom<=y){node.hidden=true;return}
  node.hidden=false
  node.style.left=x+'px'
  node.style.top=(y-display.viewOffset)+'px'
  node.style.width=(end-x)+'px'
  node.style.height=(bottom-y)+'px'
 }
 function draw(anchor,head){
  const [a,b]=head.y<anchor.y||head.y===anchor.y&&head.x<anchor.x?[head,anchor]:[anchor,head]
  const bottom=b.y+b.h,split=Math.min(a.y+a.h,bottom)
  // When both ends share part of a row, only their intersection is selected.
  // Otherwise the entire space between the two end rows stays filled.
  band(0,a.x,a.y,right,Math.min(split,b.y))
  if(split>b.y)band(1,a.x,b.y,b.x,split)
  else band(1,left,split,right,b.y)
  band(2,left,Math.max(split,b.y),b.x,bottom)
 }
 function sample(now){
  const {from,to,start,duration}=flight
  const t=Math.min(1,(now-start)/duration)
  const ease=1-(1-t)**3
  const mix=k=>from[k]+(to[k]-from[k])*ease
  return {x:mix('x'),y:mix('y'),h:mix('h')}
 }
 function tick(){
  frame=null
  if(!flight)return
  const now=performance.now()
  if(now-flight.start>=flight.duration||!$('motion').checked){reset();return}
  draw(flight.anchor,sample(now))
  frame=requestAnimationFrame(tick)
 }
 c.on('beforeSelectionChange',(_,change)=>{
  const next=change.ranges[0],mouse=change.origin==='*mouse'
  if(!$('motion').checked||(!mouse&&change.origin!=='+move')||change.ranges.length!==1||
     c.listSelections().length!==1||CodeMirror.cmpPos(next.anchor,c.getCursor('anchor'))){
   reset();return
  }
  if(!CodeMirror.cmpPos(next.head,c.getCursor()))return
  const old=geometry(CodeMirror.cmpPos(c.getCursor(),next.anchor)<0)
  pending={old,mouse}
 })
 new MutationObserver(()=>{
  if(!pending)return
  const {old,mouse}=pending
  pending=null
  const next=geometry(CodeMirror.cmpPos(c.getCursor(),c.getCursor('anchor'))<0)
  if(!next&&c.somethingSelected()||!old&&!next){reset();return}
  const anchor=(next||old).anchor
  // Mouse events can arrive faster than frames. Advance the old trajectory
  // before redirecting it so repeated events never pin the moving edge.
  const now=performance.now()
  const from=flight?sample(now):old?.head||anchor,to=next?.head||anchor
  const speed=Number($('speed').value)
  flight={anchor,from,to,start:now,duration:mouse?Math.min(85,speed*.65):speed}
  draw(anchor,from)
  overlay.hidden=false
  layer.style.visibility='hidden'
  if(!frame)frame=requestAnimationFrame(tick)
 }).observe(layer,{childList:true})
 c.on('swapDoc',reset)
 c.on('change',reset)
 c.on('blur',reset)
 c.on('refresh',reset)
}
function initAssist(){
 const tip=el(document.body,'div','assistTip')
 tip.hidden=true
 for(const c of views()){
  c.rendered=new WeakMap()
  c.on('renderLine',decorate)
  const markSelection=()=>c.getWrapperElement().classList.toggle('selecting',c.somethingSelected())
  c.on('cursorActivity',markSelection)
  c.on('swapDoc',markSelection)
  c.on('swapDoc',()=>checkLater(c))
  c.on('changes',()=>{checkLater(c);for(const v of views())if(v!==c&&v.file&&v.file!==c.file&&v.getValue().includes('import'))checkLater(v)})
  c.on('change',()=>{c.declared=null})
  c.on('focus',showIssue)
  animateSelection(c)
  const wrap=c.getWrapperElement()
  wrap.addEventListener('mousedown',e=>{
   if(!e.metaKey||e.button!==0||!e.target.closest('.CodeMirror-line'))return
   const d=wordAt(c,c.coordsChar({left:e.clientX,top:e.clientY},'window'))
   if(!d)return
   e.preventDefault();e.stopImmediatePropagation();c.focus()
   jump(c.file.id,{line:d.line,ch:d.ch},d.name.length)
  },true)
  let timer
  function hide(){clearTimeout(timer);tip.hidden=true}
  wrap.addEventListener('mouseleave',hide)
  c.on('scroll',hide)
  wrap.addEventListener('keydown',hide)
  wrap.addEventListener('mousemove',e=>{
   hide()
   if(e.buttons)return
   timer=setTimeout(()=>{
    const p=c.coordsChar({left:e.clientX,top:e.clientY},'window')
    const d=wordAt(c,p)
    const word=c.getTokenAt(p)
    const symbol=c.getLine(p.line).slice(0,word.end).match(/[\p{L}\p{N}_.]+$/u)?.[0]
    const origin=c.imports?.get(symbol)
    if((!d&&!origin)||p.outside||p.xRel>0&&p.ch===c.getLine(p.line).length)return
    tip.textContent=!d&&origin?(c.signatures?.get(symbol)||symbol)+'  ·  '+origin:(d.signature?'func '+d.signature:d.kind+' '+d.name+(d.type?': '+d.type:''))+tr('  ·  строка ')+(d.line+1)
    const preview=d&&mathPreview(c.getLine(d.line))
    if(preview)tip.textContent+='  ·  '+preview
    tip.hidden=false
    tip.style.left=Math.min(e.clientX,innerWidth-tip.offsetWidth-10)+'px'
    tip.style.top=(e.clientY>60?e.clientY-40:e.clientY+20)+'px'
   },350)
  })
 }
}
