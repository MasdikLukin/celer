'use strict'
const supportedLanguages=['en','uk','ru']
let language=supportedLanguages.includes(window.initialLanguage)?window.initialLanguage:'en'
const labels=new Map(window.translationText.trim().split('\n').map(line=>{
 const [ru,en,uk]=line.split('|')
 return [ru,{ru,en,uk}]
}))
function tr(key){
 const original=key.trim()
 let value=labels.get(original)?.[language]
 if(!value){
  const shortcut=original.match(/^(.+?)(\s+(?:· |[⌘⇧⌥]|F12).*)$/)
  if(shortcut&&labels.has(shortcut[1]))value=labels.get(shortcut[1])[language]+shortcut[2]
 }
 return value?key.replace(original,value):key
}
// Bind only fixed interface text, before loading files or project names.
const bindings=[]
function bindLabels(root){
 const walk=document.createTreeWalker(root,NodeFilter.SHOW_ELEMENT|NodeFilter.SHOW_TEXT)
 for(let node=walk.nextNode();node;node=walk.nextNode()){
  if(node.nodeType===Node.TEXT_NODE){
   if(node.parentElement.closest('script,style,#project,#language,.CodeMirror'))continue
   const key=node.data
   if(/[а-яё]/i.test(key))bindings.push(()=>{node.data=tr(key)})
  }else for(const attr of ['title','placeholder','aria-label']){
   const key=node.getAttribute(attr)
   if(key&&/[а-яё]/i.test(key))bindings.push(()=>node.setAttribute(attr,tr(key)))
  }
 }
}
function setLanguage(code,save=false){
 if(!supportedLanguages.includes(code))return
 language=code
 document.documentElement.lang=code
 document.getElementById('language').value=code
 for(const update of bindings)update()
 if(save)post('language',code)
 document.dispatchEvent(new Event('studio-language'))
}

// Keep source diagnostics unchanged for quick fixes. Substitute only the
// compiler's message in the status bar and build log, never program output.
const diagnosticPatterns=[...labels].filter(([key])=>key.includes('%1')).map(([key,text])=>{
 const parts=key.split(/%[12]/).map(part=>part.replace(/[.*+?^${}()|[\]\\]/g,'\\$&'))
 return [new RegExp('^'+parts.join('(.+?)')+'$'),text]
})
function diagnostic(message){
 if(message==='Check for null or use ?.')return tr('Проверьте значение на null или используйте ?.')
 if(message==='Assertion failed')return tr('Проверка не пройдена')
 if(language==='ru')return message
 if(labels.has(message))return tr(message)
 for(const [pattern,text] of diagnosticPatterns){
  const args=pattern.exec(message)
  if(args)return text[language].replace(/%([12])/g,(_,i)=>args[i])
 }
 return message
}
function buildLog(output){
 return output.split('\n').map(row=>{
  if(row.startsWith('  = '))return '  = '+diagnostic(row.slice(4))
  if(/^\s*\d+ \|/.test(row))return row
  return row.replace(/([EW]\d{4} · )(.+)/,(_,prefix,message)=>prefix+diagnostic(message))
 }).join('\n')
}
