let workspace,entry,restoring=new Map(),restoreActive,pendingRun
const autoTimers=new Map()
function remember(){
 if(!workspace||!active||restoring.size||localStorage.restore==='false')return
 const tabs=docs.filter(f=>f.path?.startsWith(workspace+'/')).map(f=>({path:f.path.slice(workspace.length+1),cursor:(cm.file===f?cm:f.doc).getCursor(),pinned:f.pinned}))
 localStorage['session:'+workspace]=JSON.stringify({tabs,active:active.path})
}
function restore(data){
 let saved=null
 if(localStorage.restore!=='false'){
  try{saved=JSON.parse(localStorage['session:'+workspace])}catch{}
 }
 if(data.initial){activate(data.initial);return}
 if(saved){
  restoreActive=saved.active
  for(const tab of saved.tabs){
   const row=tree.find(f=>f.path===tab.path&&f.dir==='0')
   if(row)restoring.set(row.id,tab)
  }
 }
 if(restoring.size){for(const id of restoring.keys())activate(id)}
 else{
  let item=entry||tree.find(f=>f.path.endsWith('.cel'))||tree.find(f=>f.dir==='0')
  if(item)activate(item.id);else receive('new')
 }
}
function afterRead(f){
 if(restoring.has(f.id)){
  f.doc.setCursor(restoring.get(f.id).cursor);restoring.delete(f.id)
  if(!restoring.size)select(docs.find(d=>d.path===restoreActive)||f)
 }
 if(pendingRun===f.id){pendingRun=null;startRun()}
}
function autosave(f){
 clearTimeout(autoTimers.get(f))
 if(!f.path||localStorage.autosave==='false'||!dirty(f))return
 autoTimers.set(f,setTimeout(()=>{
  autoTimers.delete(f)
  if(docs.includes(f)&&dirty(f)&&localStorage.autosave!=='false')post('auto',f.id,{name:f.name,text:f.doc.getValue(f.crlf?'\r\n':'\n')})
 },1000))
}
function pathsChanged(paths){
 for(const f of [...docs]){
   if(!(f.id in paths))continue
   if(!paths[f.id])docs.splice(docs.indexOf(f),1)
   else{f.path=paths[f.id];f.name=f.path.split('/').pop()}
 }
 if(docs.length)select(docs.includes(active)?active:docs.at(-1))
 else receive('new')
}
function menuFor(e,item){
 const actions=[revealAction(item?.id||'')]
 const parent=item?.dir==='1'?item:tree.find(f=>f.dir==='1'&&f.path===item?.path.split('/').slice(0,-1).join('/'))
 for(const [cmd,label] of [['mkfile',tr('Новый файл…')],['mkdir',tr('Новая папка…')],['rename',tr('Переименовать…')],['trash',tr('В Корзину…')]]){
  const create=cmd.startsWith('mk')
  if(!item&&!create)continue
  actions.push([cmd,label,()=>{
    if(cmd==='trash'){
     if(docs.some(f=>dirty(f)&&(f.id===item.id||f.path?.startsWith(workspace+'/'+item.path+'/'))))return receive('error',tr('Сначала сохраните изменения'))
     post(cmd,item.id);return
    }
    const input=$('newname')
    $('namecaption').textContent=label
    input.value=create?(cmd==='mkfile'?'file.cel':'folder'):item.path.split('/').pop()
    $('namebox').showModal();input.select()
    $('nameform').onsubmit=event=>{
      event.preventDefault();$('namebox').close()
      post(cmd,create?parent?.id||'':item.id,{name:input.value.trim()})
    }
  }])
 }
 contextMenu(e,actions)
}
function setupWorkspace(){
 function mode(value){
  $('mode').value=value
  $('filemode').classList.toggle('on',value==='file')
  $('projectmode').classList.toggle('on',value==='entry')
  if(active)draw()
 }
 $('filemode').onclick=()=>mode('file')
 $('projectmode').onclick=()=>mode('entry')
 mode('file')
 $('tree').oncontextmenu=e=>menuFor(e,null)
 $('abortname').onclick=()=>$('namebox').close()
 $('project').closest('button').oncontextmenu=e=>contextMenu(e,[revealAction('')])
 $('autosave').onchange=()=>docs.forEach(autosave)
}
