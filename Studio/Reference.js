'use strict'
// Resolve stable symbol names against the bundled manual, never hardcode row offsets.
function referenceFor({name,module,owner,signature,comment,source}){
 if(!name)return ['home']
 if(signature){
  if(!ids.includes('local'))ids.push('local')
  const text=comment?[comment,comment,comment]:['Add /// above the declaration to document this function.','Добавьте /// над объявлением, чтобы описать эту функцию.','Додайте /// над оголошенням, щоб описати цю функцію.']
  pages.local={group:4,title:[name,name,name],blocks:[
   ['p',[source,source,source]],['code','Celer',signature,''],['note',text],
   ['p',['[Functions and scope](functions)','[Функции и область видимости](functions)','[Функції та область видимості](functions)']]
  ]}
  return ['local']
 }
 const exampleRoute=key=>{
  const index=pages[key].blocks.findIndex(b=>b[0]==='code'&&b[2].split(/[^a-zA-Z_0-9]/).includes(name))
  return index<0?[key]:[key,anchor(index)]
 }
 if(!module&&['unit','to','type'].includes(name))return exampleRoute('units')
 if(!module&&(/^(i?vec[234]|mat[234]|color|quat|Rect|Circle|AABB|Sphere|Plane|Ray|Transform[23]D)$/.test(owner||name)||'normalized length_squared direction_to dot cross angle_to rotated swizzle slerp inverse determinant perspective orthographic lerp move_towards smooth_damp smoothstep clamp remap approximately hsv hsl rgb rgba'.split(' ').includes(name)))return exampleRoute('native-math')
 if(!module&&['null','Option','Some','None','parse','upper','lower','is_some','is_none'].includes(name))return ['nullable']
 if(['Result','Ok','Err','is_ok','is_err','unwrap','unwrap_err'].includes(name))return ['results']
 if(['try','except','raise','finally','defer','with','Error','ValueError','IOError','FileNotFoundError','IndexError','KeyError','OverflowError','ZeroDivisionError','RuntimeError'].includes(name))return ['recovery']
 if(['random','datetime','os','time','uuid','color','log','matrix','vector','regex'].includes(module?.replace(/^std\./,''))||owner==='Timer')return ['toolkit']
 if(['trim','replace','repeat','split','starts_with','ends_with','capitalize','filter','map','sum','average','sort_by','zip','chunk','any','all','flatten','unique','find'].includes(name)&&owner)return ['express']
 const family=({'File':'fs','Json':'json','Toml':'toml'})[owner]
 const area=family||module?.replace(/^std\./,'')
 const collection=['list','dict','set'].includes(owner)
 if(!collection){
  const hits=[]
  for(const key of ids)pages[key].blocks.forEach((block,i)=>{
   if(block[0]!=='api')return
   const scope=block[1]
   if(area&&area!==scope)return
   entries(block).forEach((line,j)=>{
    const [prefix,method]=line.split('  ·  ')
    if(method&&!prefix.split(', ').includes(owner)&&owner)return
    const symbol=(method||line).split('(')[0]
    if(scope==='fields'){
     if(owner!==prefix||!method.split(', ').some(f=>f.split(':')[0]===name))return
    }else if(symbol!==(family?owner+'.'+name:name))return
    hits.push([key,anchor(i,j)])
   })
  })
  if(hits.length&&(area||owner||hits.length===1))return hits[0]
 }
 if(area==='canvas')return ['api']
 if(area&&Object.hasOwn(pages,area))return [area]
 if(!module||collection){
  const i=pages.builtins.blocks.findIndex(b=>b[0]==='h'&&t(b[1]).split(' · ').includes(name))
  if(i>=0)return ['builtins',anchor(i)]
 }
 for(const [key,terms] of Object.entries({
  testing:'test assert',shortcuts:'repeat loop',bindings:'let var const bool char byte uint i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 true false',
  functions:'func main return void',control:'if elif else for while break continue',numbers:'div and or not',
  structs:'struct mut self operator',enums:'enum match case',collections:'list array any',
  tables:'dict set tuple',modules:'import from as private public internal',canvas:'canvas',math:'PI E'
 }))if(terms.split(' ').includes(name))return [key]
 if(module?.startsWith('std.'))return ['modules']
 return null
}
let lastStudioLanguage
function openStudioDocs(context,locale){
 if(lastStudioLanguage!==locale){lang=locale;li=langs.indexOf(lang);lastStudioLanguage=locale}
 const route=referenceFor(context)
 $('#search').close()
 const destination=url(...(route||['home']))
 if(location.hash===destination)render()
 else location.hash=destination
 if(!route){search();$('#query').value=context.name;lookup()}
}
