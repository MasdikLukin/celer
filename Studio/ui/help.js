'use strict'
// Send symbol metadata only. The manual runs in a separate, unprivileged web view.
function helpContext(c){
 const pos=c.getCursor(),line=c.getLine(pos.line)
 const at=[...line.matchAll(/[\p{L}_][\p{L}\p{N}_]*/gu)].find(m=>m.index<=pos.ch&&pos.ch<=m.index+m[0].length)
 if(!at)return {}
 const p={line:pos.line,ch:at.index+1}
 if(['comment','string'].includes(c.getTokenTypeAt(p)))return {}
 const name=at[0],left=line.slice(0,at.index)
 const remote=c.importedHelp?.get(pos.line+':'+(at.index+name.length))
 if(remote)return {name,...remote}
 const receiver=left.match(/([\p{L}_][\p{L}\p{N}_.]*)\s*\.\s*$/u)?.[1]||''
 const key=receiver?receiver+'.'+name:name
 const local=wordAt(c,p)
 const vars=visibleDeclarations(c,pos.line)
 const owner=vars.find(d=>d.name===receiver)?.type?.split('[')[0]||''
 const origin=c.imports?.get(key)||''
 const signature=c.signatures?.get(key)
 if(local?.kind==='func'&&(!receiver||(!origin&&owner&&declarations(c).some(d=>d.kind==='struct'&&d.name===owner)))){
  const comments=[]
  for(let i=local.line-1;i>=0;i--){
   const comment=/^\s*\/\/\/\s?(.*)/.exec(c.getLine(i))
   if(!comment)break
   comments.unshift(comment[1])
  }
  return {name,signature:'func '+local.signature,comment:comments.join('\n'),source:c.file.name+' · '+(local.line+1)}
 }
 let module=origin,canonical=signature?.split('(')[0]||name
 // Resolve aliases even before the first asynchronous analysis completes.
 for(let n=0;n<c.lineCount();n++){
  const row=c.getLine(n).split('//')[0].trim()
  const full=/^import\s+([\w.]+)(?:\s+as\s+(\w+))?$/.exec(row)
  if(full){
   const alias=full[2]||full[1]
   if(receiver===alias||(!receiver&&name===alias))module=full[1]
  }
  const from=/^from\s+([\w.]+)\s+import\s+(.+)$/.exec(row)
  if(!from||receiver)continue
  for(const spec of from[2].split(',')){
   const [symbol,alias]=spec.trim().split(/\s+as\s+/)
   if((alias||symbol)===name){module=from[1];canonical=symbol}
  }
 }
 return {name:canonical,owner,module}
}
document.addEventListener('keydown',event=>{
 if(event.key!=='F1'||event.metaKey||event.altKey||event.ctrlKey||event.shiftKey)return
 event.preventDefault()
 event.stopImmediatePropagation()
 if(!event.repeat&&!document.querySelector('dialog[open]'))receive('contextHelp')
},true)
