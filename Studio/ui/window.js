'use strict'
// The editor toolbar and the project picker's top margin are web content.
function windowChrome(event){
 if(event.button!==0||event.target.closest('button,input,select,a,dialog,[data-c],#mode'))return
 return event.target.closest('body > header') ||
   (event.target===document.body&&event.clientY<parseFloat(getComputedStyle(document.body).paddingTop)) ||
   (document.body.classList.contains('zen')&&event.target.matches('main')&&event.clientY<32)
}
let press
document.addEventListener('mousedown',e=>{press=windowChrome(e)?e:null})
document.addEventListener('mouseup',()=>press=null)
window.addEventListener('blur',()=>press=null)
document.addEventListener('mousemove',e=>{
 if(!press||!(e.buttons&1)||Math.hypot(e.clientX-press.clientX,e.clientY-press.clientY)<3)return
 press=null
 post('dragWindow')
})
document.addEventListener('dblclick',event=>{
 if(windowChrome(event)){
  event.preventDefault()
  post('maximize')
 }
})
function contextMenu(event,actions){
 event.preventDefault()
 event.stopPropagation()
 const menu=document.getElementById('context')
 menu.replaceChildren()
 for(const [cmd,label,run] of actions){
  const button=document.createElement('button')
  button.className=cmd
  button.textContent=label
  button.onclick=()=>{menu.hidden=true;run()}
  menu.append(button)
 }
 menu.hidden=false
 menu.style.left=Math.max(0,Math.min(event.clientX,innerWidth-menu.offsetWidth-8))+'px'
 menu.style.top=Math.max(0,Math.min(event.clientY,innerHeight-menu.offsetHeight-8))+'px'
}
function revealAction(id){
 return ['reveal',tr('Показать в Finder'),()=>post('reveal',id)]
}
function hideContext(){document.getElementById('context').hidden=true}
document.addEventListener('mousedown',e=>{if(!e.target.closest('#context'))hideContext()})
document.addEventListener('keydown',e=>{
 if(e.key==='Escape'&&!document.getElementById('context').hidden){
  hideContext()
  e.stopImmediatePropagation()
 }
},true)
window.addEventListener('blur',hideContext)
window.addEventListener('resize',hideContext)
