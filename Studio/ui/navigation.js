'use strict'
const past=[],future=[]
let destination,chooser,searchID=0,searchTimer
const titles={everywhere:'Поиск везде',quick:'Найти файл',global:'Поиск по проекту',recent:'Недавние файлы'}
const actions={format:'Форматировать код',symbolRename:'Переименовать совпадения',usages:'Найти использования',history:'История сеанса',bench:'Запустить бенчмарк',tests:'Запустить тесты файла  ⇧⌘T',docs:'Документация',contextHelp:'Контекстная справка',quick:'Найти файл  ⌘P',global:'Поиск по проекту  ⇧⌘F',recent:'Недавние файлы  ⌘E',replace:'Найти и заменить  ⌘R',definition:'К объявлению  F12',fix:'Быстрое исправление  ⌥Enter',back:'Назад  ⌘[',forward:'Вперёд  ⌘]',prefs:'Настройки',split:'Разделить редактор',zen:'Режим Zen',home:'Список проектов  ⇧⌘P',run:'Запустить файл',outline:'Структура',side:'Панель проекта',open:'Открыть файл',new:'Новый файл',save:'Сохранить'}
function notice(text){
 $('toast').textContent=text;$('toast').hidden=false
 clearTimeout(timeout);timeout=setTimeout(()=>$('toast').hidden=true,3000)
}
function position(){return {id:active.id,pos:cm.getCursor()}}
function record(){
 if(!active||restoring.size)return
 past.push(position());if(past.length>100)past.shift()
 future.length=0
}
function leaving(f){
 if(f!==active&&docs.includes(active)&&!destination)record()
}
function arrived(f){
 if(f.path&&workspace&&!restoring.size){
  const key='recent:'+workspace
  localStorage[key]=JSON.stringify([f.path,...JSON.parse(localStorage[key]||'[]').filter(p=>p!==f.path)].slice(0,40))
 }
 if(destination?.id!==f.id)return
 const {pos,length}=destination
 destination=null
 if(pos){
  if(pos.scalar)pos.ch=[...(cm.getLine(pos.line)||'')].slice(0,pos.ch).join('').length
  cm.setSelection(pos,{line:pos.line,ch:pos.ch+(length||0)})
  cm.scrollIntoView(pos,70)
 }
}
function jump(id,pos,length,remember=true){
 if(remember)record()
 destination={id,pos,length}
 if(id===active.id){arrived(active);cm.focus()}else activate(id)
}
function travel(from,to){
 while(from.length){
  const {id,pos}=from.pop()
  if(!docs.some(d=>d.id===id)&&!tree.some(d=>d.id===id))continue
  to.push(position());jump(id,pos,0,false);return
 }
 notice(tr('История пуста'))
}
function replaceMatches(all){
 const q=$('query').value,value=$('replacement').value
 if(!q)return
 if(!all){
  if(cm.getSelection().toLowerCase()!==q.toLowerCase())find()
  if(cm.getSelection().toLowerCase()!==q.toLowerCase())return
  cm.replaceSelection(value,'end','+replace');find();return
 }
 let n=0
 cm.operation(()=>{
  const cursor=cm.getSearchCursor(q,{line:0,ch:0},true)
  while(cursor.findNext()){cursor.replace(value);n++}
 })
 $('searchResult').textContent='× '+n
}
function closePalette(){
 clearTimeout(searchTimer);searchID++
 chooser?.box.remove();chooser=null
 cm.focus()
}
function palette(mode,title=tr(titles[mode]||''),items=[]){
 if(chooser)closePalette()
 $('prefs').hidden=$('find').hidden=true
 const box=el(document.body,'section','palette')
 el(box,'b','',title)
 const input=el(box,'input','')
 input.placeholder=mode==='everywhere'?tr('Файлы, переменные, команды и текст…'):tr('Введите запрос…')
 input.hidden=mode==='fix'
 const list=el(box,'div','choices')
 el(box,'small','',tr('↑ ↓  Выбор      ↵  Открыть      Esc  Закрыть'))
 chooser={mode,box,input,list,items}
 input.oninput=refreshChoices
 box.tabIndex=-1
 ;(input.hidden?box:input).focus()
 refreshChoices()
}
function renderChoices(rows,placeholder=tr('Ничего не найдено')){
 const {list}=chooser
 list.replaceChildren();chooser.index=0
 for(const row of rows.slice(0,200)){
  const b=el(list,'button','')
  el(b,'span','',row.label)
  el(b,'small','',row.detail||'')
  b.onclick=()=>{closePalette();row.run()}
 }
 if(!list.children.length)el(list,'small','empty',placeholder)
 highlightChoice(0)
}
function highlightChoice(step){
 const list=chooser.list
 if(!list.children.length)return
 list.querySelector('.chosen')?.classList.remove('chosen')
 const i=chooser.index=(chooser.index+step+list.children.length)%list.children.length
 list.children[i].classList.add('chosen')
 list.children[i].scrollIntoView({block:'nearest'})
}
function refreshChoices(){
 clearTimeout(searchTimer)
 const id=String(++searchID)
 const {mode,input,items}=chooser
 if(mode==='fix')return renderChoices(items)
 const q=input.value.toLowerCase(),rows=[]
 const files=tree.filter(f=>f.dir==='0')
 for(const f of docs)if(!files.some(t=>t.id===f.id))files.push(f)
 if(mode==='everywhere'){
  for(const d of declarations(cm))if(d.name.toLowerCase().includes(q))
   rows.push({label:d.name,detail:active.name+' · '+(d.line+1),run:()=>jump(active.id,{line:d.line,ch:d.ch},d.name.length)})
  for(const [cmd,label] of Object.entries(actions))if(tr(label).toLowerCase().includes(q))
   rows.push({label:tr(label),detail:tr('Команда'),run:()=>receive(cmd)})
 }
 if(mode==='recent'){
  const recent=JSON.parse(localStorage['recent:'+workspace]||'[]')
  for(const path of recent){
   const file=files.find(f=>f.path===path||workspace+'/'+f.path===path)
   if(file&&path.toLowerCase().includes(q))rows.push({label:file.name,detail:file.path,run:()=>jump(file.id)})
  }
 }else if(mode!=='global'){
  for(const f of files)if((f.path||f.name).toLowerCase().includes(q))
   rows.push({label:f.name,detail:f.path,run:()=>jump(f.id)})
 }
 if(!q||!['global','everywhere'].includes(mode))return renderChoices(rows,mode==='global'?tr('Введите текст для поиска'):undefined)
 const open=docs.filter(d=>tree.some(t=>t.id===d.id)||mode==='everywhere')
 for(const d of open)d.doc.eachLine(l=>{
  if(rows.length>=200)return true
  const ch=l.text.toLowerCase().indexOf(q),line=d.doc.getLineNumber(l)
  if(ch>=0)rows.push(hitRow(d,line,ch,q.length,l.text.slice(Math.max(0,ch-40),ch+100)))
 })
 chooser.local=rows
 renderChoices(rows,tr('Поиск…'))
 searchTimer=setTimeout(()=>post('search',id,{query:input.value,skip:open.map(d=>d.id).join(',')}),180)
}
function hitRow(f,line,ch,length,snippet){
 return {label:snippet.trim(),detail:(f.path||f.name)+' · '+(line+1),run:()=>jump(f.id,{line,ch},length)}
}
function navigateCommand(cmd,data){
 if(cmd==='analysis'){applyAnalysis(data);return true}
 if(cmd==='hits'){
  if(chooser&&data.id===String(searchID)){
   const rows=chooser.local
   for(const h of data.rows){
    const f=tree.find(t=>t.id===h.id)
    if(f)rows.push(hitRow(f,+h.line,+h.ch,+h.length,h.snippet))
   }
   renderChoices(rows)
  }
  return true
 }
 if(cmd==='error')destination=null
 if(chooser&&['find','replace','prefs','close','new','open','file','fix','docs','contextHelp','split','run','definition','back','forward'].includes(cmd))closePalette()
 if(!active)return false
 if(Object.hasOwn(titles,cmd)){palette(cmd);return true}
 if(cmd==='back'||cmd==='forward'){cmd==='back'?travel(past,future):travel(future,past);return true}
 if(cmd==='once'||cmd==='all'){replaceMatches(cmd==='all');return true}
 if(cmd==='fix'){quickFix();return true}
 if(cmd==='definition'){
  const d=wordAt(cm,cm.getCursor())
  if(d)jump(active.id,{line:d.line,ch:d.ch},d.name.length)
  else notice(tr('Объявление не найдено'))
  return true
 }
 return false
}
function initNavigation(){
 let shift=0,alone=false
 document.addEventListener('keydown',e=>{
  if(document.querySelector('dialog[open]'))return
  alone=e.key==='Shift'&&!e.repeat&&!e.metaKey&&!e.ctrlKey&&!e.altKey
  if(!alone)shift=0
  if(chooser){
   if(!['ArrowDown','ArrowUp','Enter','Escape'].includes(e.key))return
   e.preventDefault();e.stopImmediatePropagation()
   if(e.key==='Escape')closePalette()
   else if(e.key==='Enter')chooser.list.querySelector('button.chosen')?.click()
   else highlightChoice(e.key==='ArrowDown'?1:-1)
  }else if(e.key==='F12'||(e.key==='Enter'&&e.altKey)){
   e.preventDefault();e.stopImmediatePropagation();receive(e.key==='F12'?'definition':'fix')
  }
 },true)
 document.addEventListener('keyup',e=>{
  if(e.key!=='Shift'||!alone||!active)return
  alone=false
  if(shift&&e.timeStamp-shift<380){shift=0;receive('everywhere')}
  else shift=e.timeStamp
 })
 document.addEventListener('mousedown',e=>{
  alone=false
  if(chooser&&!chooser.box.contains(e.target))closePalette()
 })
 $('replacement').onkeydown=e=>{if(e.key==='Enter')replaceMatches(e.metaKey)}
}
