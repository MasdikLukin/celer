let primary,secondary,applySettings,dragged
const views=()=>[primary,secondary]
function attach(c,f){
 if(c.file===f)return
 const old=c.file,oldDoc=c.getDoc()
 c.file=f
 c.swapDoc(f?(c===primary?f.doc:f.doc.linkedDoc({sharedHist:true})):new CodeMirror.Doc('','celer'))
 if(c===secondary&&old)old.doc.unlinkDoc(oldDoc)
}
function paneLabels(){
 for(const view of views()){
  const pane=view.getWrapperElement().parentNode.parentNode
  pane.dataset.name=view.file?.name||''
  pane.classList.toggle('current',view===cm)
 }
 scheduleMap()
}
function split(){
 if(!active)return
 const open=!secondary.file
 if(open)attach(secondary,active)
 else{
  const keep=active
  const pos=cm.getCursor()
  attach(secondary,null)
  cm=primary
  select(keep);cm.setCursor(pos)
 }
 $('second').parentElement.hidden=$('divider').hidden=!open
 $('panes').classList.toggle('split',open)
 document.querySelector('[data-c=split]').classList.toggle('on',open)
 if(open)secondary.focus()
 paneLabels()
}
function tabEvents(f){
 const t=f.tab
 t.draggable=true
 t.ondragstart=e=>{dragged=f;e.dataTransfer.setData('text/plain',f.name);e.dataTransfer.effectAllowed='move'}
 t.ondragend=()=>{dragged=null;t.classList.remove('landing')}
 t.ondragover=e=>{if(dragged&&!!dragged.pinned===!!f.pinned){e.preventDefault();t.classList.add('landing')}}
 t.ondragleave=()=>t.classList.remove('landing')
 t.ondrop=e=>{
  e.preventDefault();t.classList.remove('landing')
  if(!dragged||dragged===f)return
  const index=docs.indexOf(f)
  docs.splice(docs.indexOf(dragged),1);docs.splice(index,0,dragged)
  syncTabs();remember()
 }
 const pin=el(t,'span','pin','◆')
 pin.title=tr('Закрепить / открепить')
 pin.onclick=e=>{
  e.stopPropagation();f.pinned=!f.pinned
  docs.sort((a,b)=>Number(!!b.pinned)-Number(!!a.pinned))
  syncTabs();remember()
 }
 t.oncontextmenu=e=>{
  const actions=[['togglePin',f.pinned?tr('Открепить'):tr('Закрепить'),()=>pin.click()]]
  if(f.path)actions.unshift(revealAction(f.id))
  contextMenu(e,actions)
 }
}
function lineAction(c,action){
 const ranges=c.listSelections()
 const groups=[]
 for(const r of ranges){
  const a=r.from().line,b=Math.max(a,r.to().line-(r.to().ch===0?1:0))
  const last=groups.at(-1)
  if(last&&last.b+1>=a)last.b=Math.max(b,last.b)
  else groups.push({a,b})
 }
 if(action==='up'&&groups[0].a===0||action==='down'&&groups.at(-1).b===c.lastLine())return
 const start=line=>({line,ch:0}),end=line=>({line,ch:c.getLine(line).length})
 c.operation(()=>{
  for(const {a,b} of [...groups].reverse()){
   const block=c.getRange(start(a),end(b))
   if(action==='duplicate')c.replaceRange('\n'+block,end(b))
   if(action==='up')c.replaceRange(block+'\n'+c.getLine(a-1),start(a-1),end(b))
   if(action==='down')c.replaceRange(c.getLine(b+1)+'\n'+block,start(a),end(b+1))
   if(action==='delete'){
    if(b<c.lastLine())c.replaceRange('',start(a),start(b+1))
    else c.replaceRange('',a?end(a-1):start(0),end(b))
   }
  }
  if(action==='delete'){
   let removed=0
   c.setSelections(groups.map(({a,b})=>{
    const anchor=start(Math.min(c.lastLine(),a-removed));removed+=b-a+1;return {anchor,head:anchor}
   }))
  }else{
   c.setSelections(ranges.map(r=>{
    let offset=action==='up'?-1:1
    if(action==='duplicate')offset=groups.filter(g=>g.a<=r.from().line).reduce((n,g)=>n+g.b-g.a+1,0)
    const pos=p=>({line:p.line+offset,ch:p.ch})
    return {anchor:pos(r.anchor),head:pos(r.head)}
   }))
  }
 })
}
function multiEnter(c){
 c.replaceSelections(c.listSelections().map(r=>{
  const p=r.from(),s=c.getLine(p.line).slice(0,p.ch)
  return '\n'+s.match(/^\s*/)[0]+(/[:\[({]\s*(\/\/.*)?$/.test(s)?'    ':'')
 }),'end','+input')
}
function configure(c){
 c.setOption('cursorBlinkRate',0)
 c.setOption('configureMouse',(_,repeat,e)=>({unit:e.altKey?'char':undefined,addNew:e.altKey||e.metaKey}))
 c.addKeyMap({'Cmd-D':v=>lineAction(v,'duplicate'),'Cmd-Backspace':v=>lineAction(v,'delete'),
 'Alt-Up':v=>lineAction(v,'up'),'Alt-Down':v=>lineAction(v,'down'),Enter:multiEnter})
 c.setOption('foldOptions',{rangeFinder:foldRange,widget:' … '})
 c.on('renderLine',(v,l,node)=>{
  const columns=CodeMirror.countColumn(l.text,null,4)
  if(columns>=4&&$('guides')?.checked){
   const width=v.defaultCharWidth()*4
   node.style.backgroundImage='repeating-linear-gradient(to right,var(--edge) 0px 1px,transparent 1px '+width+'px)'
   node.style.backgroundPosition='12px 0'
   node.style.backgroundRepeat='no-repeat'
   node.style.backgroundSize=(Math.floor(columns/4)*width)+'px 100%'
  }
 })
 c.on('focus',()=>{
  if(cm===c||!c.file)return
  cm=c;last=null;active=c.file;draw();symbols();paneLabels();cursorUpdate(c)
 })
 c.on('cursorActivity',()=>{if(c===cm)remember()})
 c.on('swapDoc',()=>{if(c.state.matchHighlighter?.overlay)c.setOption('highlightSelectionMatches',c.getOption('highlightSelectionMatches'))})
 c.on('inputRead',(v,ch)=>{if(!['string','comment'].includes(v.getTokenTypeAt(v.getCursor()))&&v.listSelections().length===1&&ch.origin==='+input'&&/(?:[\p{L}_]{2}|[\p{L}_0-9]\.)$/u.test(v.getLine(v.getCursor().line).slice(0,v.getCursor().ch))&&!v.state.completionActive)hint()})
 c.on('change',()=>{
  if(!c.file||!c.file.tab)return
  mapCache=null;updateModified(c.file);autosave(c.file);scheduleMap()
  clearTimeout(structureTimer);structureTimer=setTimeout(symbols,180)
 })
 c.on('scroll',()=>{if(c===cm)scheduleMap()})
 new MutationObserver(()=>cursorUpdate(c)).observe(c.getWrapperElement().querySelector('.CodeMirror-cursors'),{childList:true})
 new ResizeObserver(()=>{c.refresh();scheduleMap()}).observe(c.getWrapperElement().parentNode)
 smoothWheel(c)
}
let mapFrame, mapCache
function scheduleMap(){
 if(mapFrame)return
 mapFrame=requestAnimationFrame(()=>{
  mapFrame=0
  const canvas=$('minimap'),w=canvas.clientWidth,h=canvas.clientHeight
  if(!w||!h)return
  const ctx=canvas.getContext('2d'),ratio=devicePixelRatio
  canvas.width=w*ratio;canvas.height=h*ratio;ctx.scale(ratio,ratio)
  const style=getComputedStyle(document.body)
  const step=Math.min(4,h/cm.lineCount())
  canvas.step=step
  const stride=Math.max(1,Math.floor(1/step))
  const palette=['--dim','--tint','--blue'].map(k=>style.getPropertyValue(k)).join('/')
  if(mapCache?.doc===cm.getDoc()&&mapCache.w===w&&mapCache.h===h&&mapCache.ratio===ratio&&mapCache.palette===palette){
   ctx.drawImage(mapCache.bitmap,0,0,w,h)
  }else{
  for(let i=0;i<cm.lineCount();i+=stride){
   const line=cm.getLine(i).slice(0,85).replaceAll('\t','    ')
   ctx.fillStyle=style.getPropertyValue(/^\s*\/\//.test(line)?'--dim':/\b(var|let|func|const)\b/.test(line)?'--tint':'--blue')
   for(const word of line.matchAll(/\S+/g))ctx.fillRect(3+word.index,i*step,word[0].length,Math.max(1,step*.65))
  }
  const bitmap=document.createElement('canvas')
  bitmap.width=canvas.width;bitmap.height=canvas.height
  bitmap.getContext('2d').drawImage(canvas,0,0)
  mapCache={bitmap,w,h,ratio,palette,doc:cm.getDoc()}
  }
  const info=cm.getScrollInfo(),height=cm.lineCount()*step
  ctx.fillStyle=style.getPropertyValue('--tint');ctx.globalAlpha=.14
  ctx.fillRect(0,height*info.top/info.height,w,Math.max(6,height*info.clientHeight/info.height))
 })
}
function drag(e,move){
 e.onpointerdown=event=>{
  e.setPointerCapture(event.pointerId)
  document.body.classList.add('dragging')
  e.onpointermove=move;move(event)
 }
 e.onlostpointercapture=()=>{e.onpointermove=null;document.body.classList.remove('dragging')}
}
function initFeatures(){
 primary=cm
 secondary=CodeMirror($('second'),{...primary.options,value:'',gutters:[]})
 for(const c of views())configure(c)
 applySettings=initSettings(()=>{
  $('minimap').hidden=!$('map').checked
  for(const c of views()){
   c.setOption('lineWrapping',$('wrap').checked)
   c.setOption('gutters',$('fold').checked?['testGutter','CodeMirror-linenumbers','CodeMirror-foldgutter']:['testGutter','CodeMirror-linenumbers'])
   if(!$('fold').checked&&c.getOption('foldGutter'))c.execCommand('unfoldAll')
   c.setOption('foldGutter',$('fold').checked)
   c.setOption('highlightSelectionMatches',$('matches').checked?{minChars:1,delay:65,wordsOnly:true}:false)
   c.refresh()
  }
  scheduleMap()
 })
 const set=(key,n,unit='px')=>{
  document.body.style.setProperty('--'+key,n+unit);localStorage[key]=n
 }
 set('sidebar',Number(localStorage.sidebar)||240)
 set('consoleHeight',Number(localStorage.consoleHeight)||165)
 set('splitWidth',Number(localStorage.splitWidth)||50,'%')
 drag($('resizeSide'),e=>set('sidebar',Math.max(165,Math.min(innerWidth*.42,e.clientX-50))))
 drag($('resizeConsole'),e=>set('consoleHeight',Math.max(85,$('console').getBoundingClientRect().bottom-e.clientY)))
 drag($('divider'),e=>{
  const rect=$('panes').getBoundingClientRect()
  set('splitWidth',Math.max(25,Math.min(75,(e.clientX-rect.left)*100/(rect.width-$('minimap').clientWidth))),'%')
 })
 drag($('minimap'),e=>{
  const line=Math.floor((e.clientY-$('minimap').getBoundingClientRect().top)/$('minimap').step)
  cm.scrollTo(null,cm.heightAtLine(Math.min(cm.lastLine(),line),'local')-cm.getScrollInfo().clientHeight/2)
 })
}
