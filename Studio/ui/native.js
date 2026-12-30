'use strict'
const nativeTypes='vec2 vec3 vec4 ivec2 ivec3 ivec4 mat2 mat3 mat4 quat color Rect Circle AABB Sphere Ray Plane Transform2D Transform3D'
const nativeFunctions='clamp lerp remap inverse_lerp smoothstep smooth_damp move_towards wrap ping_pong approximately rgb rgba hsv hsl PI TAU E INF NAN'
const unitGroups=[
 {mm:.001,cm:.01,m:1,km:1000},{ns:1e-9,us:1e-6,ms:.001,s:1,min:60,h:3600},
 {mg:1e-6,g:.001,kg:1,t:1000},{deg:Math.PI/180,rad:1},{px:1},
 {B:1,KB:1e3,MB:1e6,GB:1e9,KiB:1024,MiB:1048576,GiB:1073741824},
 {Hz:1,kHz:1e3,MHz:1e6,GHz:1e9}]
const unitPattern=new RegExp('^\\d+(?:\\.\\d+)?(?:'+unitGroups.flatMap(Object.keys).join('|')+')\\b')
function nativeMembers(type,id){
 const units=unitGroups.find(g=>Object.hasOwn(g,type))
 let fields='', calls=''
 if(units)fields='value '+Object.keys(units).map(n=>'to('+n+')').join(' ')
 if(/^i?vec[234]$/.test(type)){
  fields='xyzw'.slice(0,+type.at(-1)).split('').join(' ')+' xy'+(type.endsWith('2')?'':' xz xyz')
  calls='length length_squared dot distance_to angle_to'
  if(type.startsWith('vec'))calls+=' normalized direction_to lerp move_towards reflect clamp limit_length'+(type==='vec4'?'':' rotated')+(type==='vec3'?' cross':'')
 }
 if(/^i?vec[234]$/.test(id))fields='ZERO ONE UP DOWN LEFT RIGHT'+(id.endsWith('2')?'':' FORWARD BACK')
 if(type==='color'){fields='r g b a';calls='lighter darker inverted mix with_alpha to_hex'}
 if(id==='color')fields='RED GREEN BLUE YELLOW WHITE BLACK PURPLE TRANSPARENT'
 if(/^mat[234]$/.test(type))calls='transposed inverse determinant'+(type==='mat2'?'':' transform')
 if(/^mat[234]$/.test(id))calls='identity rotate'+(id==='mat2'?'':' translate scale')+(id==='mat4'?' rotate_x rotate_y rotate_z look_at perspective orthographic':'')
 if(id==='quat')calls='euler look_at'
 if(type==='quat')calls='slerp rotate'
 if(['Circle','Sphere','Rect','AABB'].includes(type))calls='contains intersects'
 return fields.split(' ').filter(Boolean).map(text=>({text})).concat(calls.split(' ').filter(Boolean).map(text=>({
  text,displayText:text+'()',hint(view,data){
   const call=!view.getLine(data.to.line).slice(data.to.ch).startsWith('(')
   view.replaceRange(text+(call?'()':''),data.from,data.to,'complete')
   if(call&&!['length','length_squared','normalized','identity','inverse','transposed','determinant','inverted','to_hex'].includes(text))view.setCursor(data.from.line,data.from.ch+text.length+1)
  }
 })))
}
// Preview only literal expressions. Never evaluate source text as JavaScript.
function mathPreview(line){
 const m=line.match(/^\s*(?:const|var|let)\s+\w+\s*=\s*(-?\d+(?:\.\d+)?)([a-zA-Z]*)(?:\s*([-+*/])\s*(-?\d+(?:\.\d+)?)([a-zA-Z]*))?\s*(?:\/\/.*)?$/)
 if(!m)return ''
 const [,x,a,op,y,b]=m,fmt=n=>Number(n.toPrecision(7))
 const g=unitGroups.find(g=>Object.hasOwn(g,a))
 if(!a&&!b&&op&&(+y||op!=='/'))return String(fmt(({'+':+x + +y,'-':x-y,'*':x*y,'/':x/y})[op]))
 if(!g)return ''
 if(!op)return Object.keys(g).map(k=>fmt(x*g[a]/g[k])+' '+k).join(' · ')
 if(g===unitGroups[0]&&Object.hasOwn(unitGroups[1],b)&&op==='/'&&+y)return fmt(x/y)+' '+a+'/'+b+' · '+fmt(x*g[a]/(y*unitGroups[1][b]))+' m/s'
 if(Object.hasOwn(g,b)&&['+','-'].includes(op))return fmt(+x+(op==='+'?1:-1)*y*g[b]/g[a])+' '+a
 return ''
}
function paintTokens(c){
 c.on('renderLine',(_,line,node)=>{
  if(!/0x|#/.test(line.text))return
  for(const token of node.querySelectorAll('.cm-number,.cm-string')){
   const m=token.textContent.match(/^(?:0x|"#)([\da-f]{6})(?:[\da-f]{2})?"?$/i)
   if(!m)continue
   token.style.boxShadow='inset 0 -3px #'+m[1]
   token.style.cursor='pointer'
   token.title=tr('Выбрать цвет')
  }
 })
 c.getWrapperElement().addEventListener('click',e=>{
  if(c.somethingSelected()||!e.target.style.boxShadow)return
  const p=c.coordsChar({left:e.clientX,top:e.clientY},'window')
  const t=c.getTokenAt(p)
  if(!/^(?:0x|"#)[a-f\d]{6}(?:[a-f\d]{2})?"?$/i.test(t.string))return
  const picker=document.createElement('input'),doc=c.getDoc()
  picker.type='color';picker.value='#'+t.string.slice(2,8)
  picker.style.cssText='position:fixed;opacity:0;pointer-events:none;left:'+e.clientX+'px;top:'+e.clientY+'px'
  document.body.append(picker)
  picker.onchange=()=>{
   const a={line:p.line,ch:t.start+2},b={line:p.line,ch:t.start+8}
   if(doc.getRange(a,b)===t.string.slice(2,8))doc.replaceRange(picker.value.slice(1).toUpperCase(),a,b,'color')
   picker.remove()
  }
  picker.onblur=()=>setTimeout(()=>picker.remove(),500)
  picker.click()
 })
}
