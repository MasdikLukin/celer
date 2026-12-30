'use strict'
const $=id=>document.getElementById(id), post=(cmd,id='',args={})=>window.webkit.messageHandlers.studio.postMessage({cmd,id,...args})
const paths={tests:'M8 3h8 M10 3v7L4 20q0 1 1 1h14q1 0 1-1l-6-10V3 M8 14h8',book:'M12 6Q8 3 2 5v14q6-2 10 1 4-3 10-1V5q-6-2-10 1v14',export:'M12 16V3 M6 9L12 3L18 9 M3 14V21H21V14',folder:'M2 5h7l2 2h11v13H2Z',open:'M3 19V4h7l2 3h8v3M3 19l3-8h16l-3 8Z',save:'M4 3h13l4 4v14H4ZM8 3v6h8V3M8 21v-8h9v8',find:'M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0M15 15l6 6',prefs:'M3 7h5m4 0h9M3 17h9m4 0h5M12 7a2 2 0 1 1-4 0 2 2 0 1 1 4 0M16 17a2 2 0 1 1-4 0 2 2 0 1 1 4 0',panel:'M3 4h18v16H3ZM10 4v16',lines:'M4 6h2m4 0h10M4 12h2m4 0h10M4 18h2m4 0h10',plus:'M5 12h14M12 5v14',refresh:'M20 9a8 8 0 1 0 0 6M20 4v5h-5'}
function icon(e){e.innerHTML='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round"><path d="'+paths[e.dataset.i]+'"/></svg>'}
document.querySelectorAll('i').forEach(icon)
function el(p,t,cls,text=''){let e=document.createElement(t);e.className=cls;e.textContent=text;p.append(e);return e}
const keys='func operator var let const if else elif for in repeat loop test while do match case break continue pass return yield from import as is not and or div true false null Some None Ok Err class struct enum interface extend type distinct property get set mut static public private protected internal override abstract final self weak ref unsafe async await spawn parallel serial react watch state on unit comptime macro emit require ensure using with defer try except finally raise assert immutable lazy operator'.split(' ')
const types=(nativeTypes+' int float uint byte str char any bool void list dict array set tuple Option Error ValueError FileNotFoundError IOError IndexError KeyError ZeroDivisionError OverflowError RuntimeError Result Channel Atomic Mutex i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64').split(' ')
CodeMirror.defineMode('celer',()=>({
 startState:()=>({block:'',def:false}),
 token(s,a){
 if(a.block){let str=a.block;if(s.skipTo(str[0])){while(!s.eol()&&!s.match(str))s.next()}else s.skipToEnd()
 if(s.current().endsWith(str))a.block='';return str==='*/'?'comment':'string'}
 if(s.eatSpace())return null
 if(s.match('//')||s.match('#')){s.skipToEnd();return 'comment'}
 if(s.match('/*')){a.block='*/';return 'comment'}
 if(s.match(/^r?"""/)){a.block='"""';return 'string'}
 if(s.match(/^(?:r"[^"]*"?|"(?:[^"\\]|\\.)*"?|'(?:[^'\\]|\\.)*'?)/))return 'string'
 if(s.match(/^@[\w]+/))return 'meta'
 if(s.match(unitPattern))return 'number unit'
 if(s.match(/^0x[\da-f]+/i))return 'number'
 if(s.match(/^\d[\w]*(?:\.\d\w*)?/))return 'number'
 if(s.match(/^[\p{L}_][\p{L}\p{N}_]*/u)){
 let word=s.current(),def=a.def;a.def=['func','struct','class','enum','interface','type'].includes(word)
 return def?'def':types.includes(word)?'type':keys.includes(word)?'keyword':/^[A-Z]/.test(word)?'type':s.peek()==='('?'call':null}
 s.next();return 'operator'
 },lineComment:'//'
}))
let cm=CodeMirror($('editor'),{theme:'celer',lineNumbers:true,indentUnit:4,tabSize:4,styleActiveLine:true,matchBrackets:true,autoCloseBrackets:true,cursorBlinkRate:600,extraKeys:{
 'Cmd-/':()=>receive('comment'),'Ctrl-Space':hint,'Tab':c=>c.somethingSelected()?c.indentSelection('add'):c.replaceSelection(' '.repeat(4-c.getCursor().ch%4)),'Shift-Tab':'indentLess',
 Enter:c=>{let p=c.getCursor(),line=c.getLine(p.line).slice(0,p.ch);c.replaceSelection('\n'+line.match(/^\s*/)[0]+(/:\s*(\/\/.*)?$/.test(line)?'    ':''),'end','+input')}
}})
function collectionMethods(type){
 const name=type?.split('[')[0]
 const fields=type?.slice(name.length+1,-1)||''
 const first=fields.split(',')[0].trim()||'T'
 const methods={
  list:[['append',tr('значение: ')+fields],['remove',tr('значение: ')+fields],['reserve',tr('ёмкость: int')],['clear',''],
    ...['sort','shuffle','reverse','sum','min','max','average','first','last','unique','flatten'].map(x=>[x,'']),
    ...['filter','map','find','any','all','count','sort_by'].map(x=>[x,'x => …']),
    ['insert','index: int, value: '+fields],['chunk','size: int'],['zip','other: list']],
  set:[['add',tr('значение: ')+fields],['remove',tr('значение: ')+fields],['clear','']],
  dict:[['remove',tr('ключ: ')+first],['clear','']]
 }
 return (Object.hasOwn(methods,name)?methods[name]:[]).map(([text,args])=>({
  text,displayText:text+'('+args+')',
  hint(view,data){
   const suffix=view.getLine(data.to.line).slice(data.to.ch)
   const insert=!suffix.startsWith('(')
   view.replaceRange(text+(insert?'()':''),data.from,data.to,'complete')
   if(insert&&args)view.setCursor(data.from.line,data.from.ch+text.length+1)
  }
 }))
}
function recordMembers(c,receiver,decl,line){
 const types=declarations(c).filter(d=>d.kind==='struct'||d.kind==='enum')
 const owner=receiver==='self'?types.filter(t=>t.line<line).at(-1):types.find(t=>t.name===(decl?.type||receiver))
 if(!owner)return c.builtinMembers?.get(decl?.type)||[]
 const members=[]
 for(let n=owner.line+1;n<=c.lastLine();n++){
  const row=c.getLine(n)
  if(!row.trim()||row.trimStart().startsWith('//'))continue
  if(!/^\s/.test(row))break
  const indent=CodeMirror.countColumn(row,null,4)
  if(indent!==CodeMirror.countColumn(c.getLine(owner.line+1),null,4))continue
  const match=(owner.kind==='enum'?/^\s*([\p{L}_][\p{L}\p{N}_]*)\s*(\([^)]*\))?/u:/^\s*(?:var|let|func|mut func)\s+([\p{L}_][\p{L}\p{N}_]*)\s*(\([^)]*\))?/u).exec(row)
  if(!match)continue
  const [,text,args]=match
  members.push({text,displayText:row.trim().split('=')[0].replace(/:\s*$/,'').trim(),
   hint(view,data){
    const call=args&&!view.getLine(data.to.line).slice(data.to.ch).startsWith('(')
    view.replaceRange(text+(call?'()':''),data.from,data.to,'complete')
    if(call&&args!=='()')view.setCursor(data.from.line,data.from.ch+text.length+1)
   }})
 }
 return members
}
function completions(c){
 let p=c.getCursor(),prefix=c.getLine(p.line).slice(0,p.ch).match(/[\p{L}_0-9]*$/u)[0]
 const vars=visibleDeclarations(c,p.line)
 const from={line:p.line,ch:p.ch-prefix.length}
 const imports=c.imports||new Map()
 const receiver=c.getLine(p.line).slice(0,from.ch).match(/([\p{L}_][\p{L}\p{N}_.]*)\s*(\?)?\.$/u)
 if(receiver){
  const d=vars.find(v=>v.name===receiver[1])
  const raw=d?.type||''
  const inner=raw.endsWith('?')?raw.slice(0,-1):raw.match(/^Option\[(.+)\]$/)?.[1]
  const type=receiver[2]&&inner?inner:raw
  const list=collectionMethods(type).concat(nativeMembers(type,receiver[1]),recordMembers(c,receiver[1],d&&{...d,type},p.line)).filter(m=>m.text.startsWith(prefix))
  const methods=inner&&!receiver[2]?['is_some','is_none','unwrap']:
   type.startsWith('Result[')?['is_ok','is_err','unwrap','unwrap_err']:
   type==='str'?['upper','lower','len','trim','replace','repeat','starts_with','ends_with','contains','capitalize','split']:['int','float'].includes(receiver[1])?['parse']:[]
  for(const text of methods.filter(x=>x.startsWith(prefix))){
   list.push({text,displayText:text+(text==='parse'?'(text: str) → '+receiver[1]+'?':'()'),
    hint(view,data){
     const call=!view.getLine(data.to.line).slice(data.to.ch).startsWith('(')
     view.replaceRange(text+(call?'()':''),data.from,data.to,'complete')
     if(call&&text==='parse')view.setCursor(data.from.line,data.from.ch+text.length+1)
    }})
  }
  for(const [key,origin] of imports){
   if(!key.startsWith(receiver[1]+'.'))continue
   const text=key.slice(receiver[1].length+1)
   if(text.startsWith(prefix))list.push({text,displayText:(c.signatures?.get(key)||text)+'    '+origin})
  }
  return {list,from,to:p}
 }
 const pool=[...vars.map(d=>d.name),...[...imports.keys()].map(k=>k.split('.')[0]),...keys,...types,...nativeFunctions.split(" "),...'print input range len'.split(' ')]
 const list=[...new Set(pool)].filter(x=>x.startsWith(prefix)&&x!==prefix).slice(0,80).map(text=>{
  const d=vars.find(v=>v.name===text)
  if(!d&&imports.has(text))return {text,displayText:(c.signatures?.get(text)||text)+'    '+imports.get(text)}
  return d?{text,displayText:d.signature||text+'    '+(d.type||d.kind)}:text
 })
 return {list,from,to:p}
}
function hint(){cm.showHint({completeSingle:false,hint:completions})}
let last
function cursorUpdate(view){
 if(view!==cm)return
 const p=cm.getCursor();$('pos').textContent=(p.line+1)+' : '+(p.ch+1)
 const cur=cm.getWrapperElement().querySelector('.CodeMirror-cursor')
 if(!cur)return
 let pt=[parseFloat(cur.style.left),parseFloat(cur.style.top)]
 if(last&&$('motion').checked&&Math.abs(last[1]-pt[1])<130&&Math.abs(last[0]-pt[0])<400)
 cur.animate([{transform:'translate('+(last[0]-pt[0])+'px,'+(last[1]-pt[1])+'px)'},{transform:'none'}],{duration:Number($('speed').value),easing:'ease-out'})
 last=pt
}
let busy=false,runTarget
let docs=[],active,tree=[],started=false,seq=0,timeout,structureTimer
const dialog=document.querySelector('dialog'),dirty=f=>!f.doc.isClean(f.gen)
function mark(p,f){el(p,'span',f.name.endsWith('.cel')?'cel':'other',f.name.endsWith('.cel')?'⬡':'≡')}
// A tab belongs to the document, even when Save As changes its path and id.
function syncTabs(){
 const tabs=$('tabs')
 const keep=new Set(docs.map(f=>f.tab))
 for(const tab of [...tabs.children])if(!keep.has(tab))tab.remove()
 for(const f of docs){
  if(!f.tab){
   f.tab=el(tabs,'button','tab')
   f.tab.onclick=()=>select(f)
   f.icon=el(f.tab,'span','')
   f.label=el(f.tab,'span','')
   tabEvents(f)
   f.closeButton=el(f.tab,'span','x')
   f.closeButton.onclick=e=>{e.stopPropagation();select(f);receive('close')}
  }
  const pos=docs.indexOf(f)
  if(tabs.children[pos]!==f.tab)tabs.insertBefore(f.tab,tabs.children[pos]||null)
  f.tab.classList.toggle('pinned',!!f.pinned)
  f.tab.classList.toggle('active',active===f)
  f.tab.title=f.path||f.name
  if(f.label.textContent!==f.name){
   f.label.textContent=f.name
   const cel=f.name.endsWith('.cel')
   f.icon.className=cel?'cel':'other'
   f.icon.textContent=cel?'⬡':'≡'
  }
  if(f.modified===undefined)updateModified(f)
 }
}
let reportedDirty=false
function updateModified(f){
 const changed=dirty(f)
 if(f.modified!==changed){
  f.modified=changed
  f.closeButton.textContent=changed?'•':'×'
 }
 const status=active.modified?tr('●  Есть изменения'):active.path?tr('Сохранено'):tr('Новый файл')
 if($('status').textContent!==status)$('status').textContent=status
 const anyDirty=docs.some(d=>d.modified)
 if(anyDirty!==reportedDirty){
  reportedDirty=anyDirty
  post('dirty',String(anyDirty))
 }
}
function draw(){
 $('play').disabled=!busy&&($('mode').value==='file'&&!active.name.endsWith('.cel'))
 syncTabs()
 updateModified(active)
 $('lang').textContent=active.name.endsWith('.cel')?'Celer':active.name.split('.').pop().toUpperCase()
 $('crumb').textContent=(active.path||active.name).split('/').slice(-3).join('   ›   ')
 document.querySelectorAll('#tree .row').forEach(e=>e.classList.toggle('selected',e.dataset.id===active.id))
 remember()
}
function symbols(){
 $('symbols').replaceChildren()
 cm.eachLine(l=>{
 let m=l.text.match(/^\s*(?:(?:pub\w*|private|mut|static|async|override)\s+)*(func|class|struct|enum|interface|type|property|var|let|const|for)\s+([\p{L}\w]+)/u)
 m??=l.text.match(/^(test)\s+"([^"]+)"/)||l.text.match(/^\s*()([\p{L}_][\p{L}\p{N}_, ]*)\s*:=/u)
 if(m&&!m[1])m[1]='var'
 if(m){let r=el($('symbols'),'div','row');el(r,'strong','',m[1]==='func'?'ƒ':m[1][0].toUpperCase());el(r,'span','',m[2]);el(r,'div','space');el(r,'small','',String(cm.getLineNumber(l)+1));r.onclick=()=>{cm.setCursor(cm.getLineNumber(l),0);cm.focus()}}
 })
 if(!$('symbols').children.length)el($('symbols'),'small','row',tr('Нет объявлений'))
}
function select(f){
 leaving(f)
 active=f;last=null
 for(const view of views())if(view.file&&!docs.includes(view.file))attach(view,f)
 attach(cm,f);paneLabels();arrived(f)
 $('find').hidden=true;draw();symbols();cm.focus();$('tabs').querySelector('.active').scrollIntoView({block:'nearest',inline:'nearest'})
}
function add(f){
 rememberSource(f,f.text)
 f.crlf=f.text.includes('\r\n');f.doc=new CodeMirror.Doc(f.text,'celer',0);f.gen=f.doc.changeGeneration()
 f.doc.on('change',()=>{if(f.testErrors?.length)clearTestErrors(f)})
 f.pinned=!!restoring.get(f.id)?.pinned
 docs.push(f);select(f);afterRead(f);renameFile(f)
}
function activate(id){let f=docs.find(f=>f.id===id);if(f)select(f);else post('read',id)}
function project(data){
 $('tree').replaceChildren();$('project').textContent=data.name
 workspace=data.root
 tree=data.list.sort((a,b)=>b.dir.localeCompare(a.dir)||a.path.localeCompare(b.path))
 entry=tree.find(f=>f.dir==='0'&&f.path===data.entry)
 $('mode').title=tr('Точка входа: ')+data.entry
 const groups=new Map([['',$('tree')]])
 for(const f of tree){
  const parts=f.path.split('/');f.name=parts.pop()
  const parent=groups.get(parts.join('/'));if(!parent)continue
  const row=el(parent,'div','row');row.dataset.id=f.id;row.title=f.path
  row.style.paddingLeft=(f.dir==='1'?8:24)+parts.length*15+'px'
  row.oncontextmenu=e=>menuFor(e,f)
  if(f.dir==='1'){
   const arrow=el(row,'small','','⌄'),ico=el(row,'i','');ico.dataset.i='folder';icon(ico);el(row,'span','',f.name)
   const box=el(parent,'div','');groups.set(f.path,box)
   row.onclick=()=>{box.hidden=!box.hidden;arrow.textContent=box.hidden?'›':'⌄'}
  }else{mark(row,f);el(row,'span','',f.name);row.onclick=()=>activate(f.id)}
 }
 if(!started){started=true;restore(data)}
 if(active)draw()
}
function find(back=false,first=false){
 let q=$('query').value;if(!q)return
 let c=cm.getSearchCursor(q,first?{line:0,ch:0}:cm.getCursor(back?'from':'to'),true)
 if(!c.find(back)){c=cm.getSearchCursor(q,back?{line:cm.lastLine(),ch:Infinity}:{line:0,ch:0},true);if(!c.find(back)){$('searchResult').textContent=tr('Нет');return}}
 $('searchResult').textContent='';cm.setSelection(c.from(),c.to());cm.scrollIntoView(c.from(),60)
}
function receive(cmd,data){
 if(toolsCommand(cmd,data))return
 if(cmd==='language')return setLanguage(data)
 if(navigateCommand(cmd,data))return
 switch(cmd){
 case 'zen':document.body.classList.toggle('zen');cm.focus();break
 case 'split':split();break
 case 'home':post('home');break
 case 'paths':pathsChanged(data);break
 case 'export':
  if(busy)break
  if(!entry)return receive('error',tr('Нет точки входа. Проверьте [build] entry в celer.toml'))
  if(docs.some(f=>f.name==='celer.toml'&&dirty(f)))return receive('error',tr('Сохраните celer.toml перед экспортом.'))
  $('exportEntry').textContent=$('project').textContent+'  ›  '+entry.path
  $('exportBox').showModal()
  break
 case 'exportStarted':
  busy=true
  $('console').hidden=false
  $('play').disabled=false
  $('play').classList.add('running')
  $('play').title=tr('Остановить ⌘Enter')
  $('runlabel').textContent=tr('Остановить')
  $('runfile').textContent=tr('Экспорт проекта')+' · '+({macos:'macOS',windows:'Windows',linux:'Linux'})[data]
  $('exit').className=''
  $('exit').textContent=tr('Celer 0.1.3 · Компиляция…')
  $('output').textContent=tr('Первая сборка для новой платформы может занять несколько минут.')
  break
 case 'docs':post('documentation');break
 case 'contextHelp':post('documentation','',active?.name.endsWith('.cel')?helpContext(cm):{});break
 case 'run':startRun();break
 case 'tests':if(!busy)startRun(0);break
 case 'prompt':
  if(!busy)break
  $('console').hidden=$('stdin').hidden=false
  $('output').append(document.createTextNode(data))
  $('output').scrollTop=$('output').scrollHeight
  $('exit').textContent=tr('Ожидается ввод')
  $('answer').focus();break
 case 'result':finishRun(data);break
 case 'hideconsole':if(!$('stdin').hidden){$('answer').focus();break}$('console').hidden=true;cm.focus();break
 case 'tree':project(data);break
 case 'file':if(docs.some(f=>f.id===data.id))activate(data.id);else add(data);break
 case 'sample':$('filemode').click();activate(data);break
 case 'activate':activate(data);break
 case 'new':add({id:'new'+(++seq),name:'untitled'+seq+'.cel',text:''});break
 case 'save':case 'as':if(active)post(cmd,active.id,{name:active.name,text:cm.getValue(active.crlf?'\r\n':'\n')});break
 case 'saved':{
  const f=docs.find(f=>f.id===data.old)
  if(!f)break
  const renamed=f.id!==data.id||f.name!==data.name||f.path!==data.path
  rememberSource(f,data.text)
  Object.assign(f,data)
  if(f.doc.getValue(f.crlf?'\r\n':'\n')===data.text)f.gen=f.doc.changeGeneration()
  updateModified(f)
  if(renamed){draw();for(const view of views())if(view.file===f)checkLater(view)}
  break
 }
 case 'error':pendingRun=null;restoring.clear();$('toast').textContent=data;$('toast').hidden=false;clearTimeout(timeout);timeout=setTimeout(()=>$('toast').hidden=true,4000);break
 case 'open':case 'folder':case 'refresh':post(cmd);break
 case 'close':if(!active)break;if(dirty(active)){dialog.showModal();break}
 case 'discard':dialog.close();post('close',active.id);let i=docs.indexOf(active);docs.splice(i,1);if(docs.length)select(docs[i]||docs[i-1]);else receive('new');break
 case 'cancel':dialog.close();break
 case 'undo':case 'redo':cm[cmd]();break
 case 'comment':cm.operation(()=>{let a=cm.getCursor('from').line,b=cm.getCursor('to').line,remove=cm.getLine(a).trimStart().startsWith('//');for(let i=a;i<=b;i++){let l=cm.getLine(i),n=l.search(/\S|$/);if(!remove)cm.replaceRange('// ',{line:i,ch:n});else if(l.slice(n,n+2)==='//')cm.replaceRange('',{line:i,ch:n},{line:i,ch:n+(l[n+2]===' '?3:2)})}});break
 case 'replace':case 'find':$('substitute').hidden=cmd!=='replace';$('find').hidden=false;$('query').focus();$('query').select();break
 case 'next':case 'prev':find(cmd==='prev');break
 case 'hide':
 if($('prefs').hidden&&$('find').hidden)document.body.classList.remove('zen')
 $('find').hidden=true;$('prefs').hidden=true;cm.focus();break
 case 'prefs':$('prefs').hidden=!$('prefs').hidden;if(!$('prefs').hidden){applySettings();$('done').focus()}else cm.focus();break
 case 'side':document.querySelector('aside').classList.toggle('off');document.querySelector('[data-c=side]').classList.toggle('on');break
 case 'outline':$('outline').hidden=!$('outline').hidden;document.querySelector('[data-c=outline]').classList.toggle('on');break
 case 'plus':case 'minus':case 'reset':font(cmd==='reset'?15:Number($('font').value)+(cmd==='plus'?1:-1));break
 }
}
function font(n){localStorage.font=Math.min(26,Math.max(11,n));applySettings()}
window.receive=receive
document.querySelectorAll('[data-c]').forEach(e=>e.onclick=()=>receive(e.dataset.c))
$('query').oninput=()=>find(false,true)
$('query').onkeydown=e=>{if(e.key==='Enter')find(e.shiftKey)}
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!document.querySelector('dialog[open]'))receive('hide')})
document.addEventListener('mousedown',e=>{if(!e.target.closest('#prefs,[data-c=prefs]'))$('prefs').hidden=true})
initFeatures()
initAssist()
initNavigation()
setupWorkspace()
setupTools(cm)
bindLabels(document.body)
document.addEventListener('studio-language',()=>{
 if(active){updateModified(active);symbols();showIssue()}
 $('play').title=busy?tr('Остановить ⌘Enter'):tr('Запустить ⌘Enter')
 $('runlabel').textContent=busy?tr('Остановить'):tr('Запустить')
 if(entry)$('mode').title=tr('Точка входа: ')+entry.path
 for(const f of docs)if(f.tab)f.tab.querySelector('.pin').title=tr('Закрепить / открепить')
})
setLanguage(language)
post('ready')
function smoothWheel(cm){
// Smooth discrete wheel steps. Trackpads already supply native momentum.
let targetY=0,scrollFrame=0
const scroller=cm.getScrollerElement()
scroller.addEventListener('wheel',e=>{
 if(e.ctrlKey||e.metaKey||e.deltaX||!e.deltaY||(!e.deltaMode&&Math.abs(e.deltaY)<45))return
 e.preventDefault();e.stopImmediatePropagation()
 const info=cm.getScrollInfo()
 if(!scrollFrame)targetY=info.top
 targetY=Math.max(0,Math.min(info.height-info.clientHeight,targetY+e.deltaY*(e.deltaMode?cm.defaultTextHeight():1)))
 if(scrollFrame)return
 function step(){
   let y=cm.getScrollInfo().top,delta=targetY-y
   cm.scrollTo(null,Math.abs(delta)<2?targetY:y+delta*.32)
   scrollFrame=Math.abs(delta)<2||Math.abs(cm.getScrollInfo().top-y)<.01?0:requestAnimationFrame(step)
 }
 scrollFrame=requestAnimationFrame(step)
},{capture:true,passive:false})

}
$('stdin').onsubmit=e=>{
 e.preventDefault()
 if(!busy||$('stdin').hidden)return
 const text=$('answer').value
 $('output').append(document.createTextNode(text+'\n'))
 $('answer').value=''
 $('stdin').hidden=true
 $('exit').textContent=tr('Выполнение…')
 post('stdin','',{text})
}
$('exportCancel').onclick=()=>$('exportBox').close()
$('exportForm').onsubmit=e=>{
 e.preventDefault()
 $('exportBox').close()
 if(!busy&&entry)post('exportProject',entry.id,{platform:new FormData(e.target).get('platform'),edits:moduleEdits(null)})
}
function startRun(testLine=null){
 if(busy){post('stop');$('runlabel').textContent=tr('Остановка…');return}
 if(!active)return
 let target=active
 if(testLine===null&&$('mode').value==='entry'){
  if(!entry)return receive('error',tr('Нет точки входа. Проверьте [build] entry в celer.toml'))
  target=docs.find(f=>f.id===entry.id)
  if(!target){pendingRun=entry.id;activate(entry.id);return}
 }
 if(!target.name.endsWith('.cel'))return receive('error',tr('Откройте файл .cel'))
 runTarget=target
 clearTestErrors(target)
 target.testGeneration=target.doc.changeGeneration()
 busy=true
 $('console').hidden=false
 $('play').disabled=false
 $('play').classList.add('running')
 $('play').title=tr('Остановить ⌘Enter')
 $('runlabel').textContent=tr('Остановить')
 $('runfile').textContent=target.name+(dirty(target)?tr(' · из редактора'):'')
 $('exit').className=''
 $('exit').textContent=tr('Celer 0.1.3 · Компиляция…')
 $('output').textContent=''
 post(testLine===null?'run':'tests',target.id,{line:String(testLine??0),name:target.name,text:target.doc.getValue(),edits:moduleEdits(target)})
 cm.focus()
}
function clearTestErrors(file){
 for(const mark of file.testErrors||[])mark.clear()
 file.testErrors=[]
}
function showBuildError(raw,target){
 const output=$('output')
 output.replaceChildren()
 for(const line of buildLog(raw).split('\n')){
  if(output.childNodes.length)output.append('\n')
  const match=/^(.+?\.cel):(\d+):(\d+): (E\d{4}) · (.+)$/.exec(line)
  if(!match||!target){output.append(line);continue}
  const [,file,n,col,code,message]=match
  let id=file===target.name?target.id:null
  if(!id){
   const path=target.path||''
   const root=path.includes('/src/')?path.slice(0,path.lastIndexOf('/src/')+5):path.slice(0,path.lastIndexOf('/')+1)
   id=tree.find(f=>workspace+'/'+f.path===root+file)?.id
  }
  if(!id){output.append(line);continue}
  if(code==='E0501'&&id===target.id&&target.doc.isClean(target.testGeneration)){
   const source=target.doc.getLine(+n-1)
   if(source?.trimStart().startsWith('assert')){
    const mark=target.doc.markText({line:+n-1,ch:source.search(/\S/)},{line:+n-1,ch:source.length},{className:'problem',title:message})
    target.testErrors.push(mark)
   }
  }
  const link=el(output,'button','errorLink',file+':'+n+':'+col+'  '+code)
  link.onclick=()=>jump(id,{line:+n-1,ch:+col-1,scalar:true})
  output.append(' · '+message)
 }
}
function finishRun({status,output,buildFailed}){
 busy=false
 $('stdin').hidden=true
 $('answer').value=''
 $('play').disabled=$('mode').value==='file'&&!active.name.endsWith('.cel')
 $('play').classList.remove('running')
 $('play').title=tr('Запустить ⌘Enter')
 $('runlabel').textContent=tr('Запустить')
 $('exit').className=status?'failed':'success'
 $('exit').textContent='Celer 0.1.3 · '+(status===130?tr('Остановлено'):status?tr('Ошибка'):tr('Готово'))+tr(' · Код ')+status
 if(buildFailed||/^.+\.cel:\d+:1: E0501/m.test(output))showBuildError(output,runTarget)
 else $('output').textContent=output
 $('output').scrollTop=0
}
document.addEventListener('keydown',e=>{
 if(e.key==='Enter'&&e.metaKey&&$('prefs').hidden&&!document.querySelector('dialog[open]')){e.preventDefault();e.stopPropagation();startRun()}
},true)
