// Palettes share the same roles in the project picker and editor.
const themes={
 'Celer Dark':'181922 292838 dcddec 999cba b999ff 9ddca9 ffbd84 79d8d2 89baff',
 'Celer Light':'ffffff e9ebf5 232638 656b85 7242be 217245 a5550c 127976 245bb3',
 Darcula:'2b2b2b 3c3f41 bcbec4 96999c cc7832 92b979 6897bb b69ad7 ffc66d',
 Midnight:'0c1629 182945 d5e8ff 8ba5c9 7ebaff 8bddce ffd48b b5acff 68e1ff',
 Graphite:'242528 34363a e2e3e5 a5a5ab d3c3ff b6d3a4 e1b89b 99cacc aecaf4',
 'OLED Black':'000000 101013 f3f3f7 a2a2af c2a8ff 88efae ffa888 63e6df 85bcff',
 Violet:'211732 382651 f3e9ff b09dc7 d4a2ff b9e7ab ffaeae 94dbf6 ffc987'
}
function initSettings(changed){
 const root=document.getElementById('prefs'), get=id=>document.getElementById(id)
 const defaults={theme:'Celer Dark',font:15,opacity:85,speed:105,motion:true,blink:true,wrap:false,guides:true,typeHints:true,map:true,fold:true,matches:true,autosave:true,restore:true}
 root.innerHTML=`<div class="settingsTitle"><h1>Настройки</h1><button id="done">Готово</button></div>
 <label class="languageRow"><span>Язык интерфейса</span><select id="language">
 <option value="en">English</option><option value="uk">Українська</option><option value="ru">Русский</option>
 </select></label>
 <h3>Оформление</h3><div id="palettes"></div>
 <div id="options"></div><h3>Клавиши редактора</h3>
 <p>⌘D　Дублировать　 ·　⌥↑ / ⌥↓　Переместить　 ·　⌘⌫　Удалить строку</p>
 <p>⌥ + клик　Добавить курсор　 ·　⌘⇧S　Сохранить как　 ·　Esc　Выйти из Zen</p>
 <button id="resetPrefs">Сбросить настройки</button>`
 get('language').onchange=e=>setLanguage(e.target.value,true)
 const opts=get('options')
 for(const [name,colors] of Object.entries(themes)){
  const swatch=document.createElement('button')
  const [base,panel,ink,,accent,green,orange]=colors.split(' ')
  swatch.style.cssText='background:#'+base+';color:#'+ink
  swatch.innerHTML='<span style="color:#'+accent+'">Aa</span><span style="color:#'+green+'">•</span><span style="color:#'+orange+'">•</span>'+name
  swatch.onclick=()=>{localStorage.theme=name;apply()}
  get('palettes').append(swatch)
 }
 for(const [key,label,min,max] of [
  ['opacity','Непрозрачность панелей',45,100],['font','Размер шрифта',11,26],
  ['motion','Анимация каретки и выделения'],['speed','Длительность движения',30,260],
  ['blink','Плавное мигание каретки'],['guides','Направляющие отступов'],['typeHints','Подсказки типов в редакторе'],
  ['fold','Сворачивание блоков'],['matches','Подсветка совпадений'],
  ['map','Мини-карта'],['wrap','Перенос длинных строк'],['autosave','Автосохранение через секунду'],
  ['restore','Восстанавливать вкладки и курсор']]){
   const row=document.createElement('label')
   row.innerHTML='<span>'+label+'</span>'+(min?'<output></output><input type="range" min="'+min+'" max="'+max+'">':'<input type="checkbox">')
   const input=row.querySelector('input')
   input.id=key
   input.oninput=()=>{localStorage[key]=min?input.value:input.checked;apply()}
   opts.append(row)
 }
 function apply(){
  const name=Object.hasOwn(themes,localStorage.theme)?localStorage.theme:defaults.theme
  const style=document.documentElement.style
  document.body.classList.toggle('light',name==='Celer Light')
  themes[name].split(' ').forEach((c,i)=>style.setProperty('--'+['base','panel','ink','dim','tint','green','orange','aqua','blue'][i],'#'+c))
  Array.from(get('palettes').children).forEach((b,i)=>b.classList.toggle('chosen',Object.keys(themes)[i]===name))
  for(const [key,v] of Object.entries(defaults)){
   if(key==='theme')continue
   const input=get(key)
   if(typeof v==='boolean')input.checked=(localStorage[key]??String(v))==='true'
   else{
    input.value=localStorage[key]??v
    input.previousSibling.textContent=input.value+({opacity:'%',font:' px',speed:tr(' мс')})[key]
   }
  }
  style.setProperty('--glass',get('opacity').value+'%')
  style.setProperty('--font',get('font').value+'px')
  get('speed').disabled=!get('motion').checked
  document.body.classList.toggle('blink',get('blink').checked)
  document.body.classList.toggle('typeHints',get('typeHints').checked)
  changed?.()
 }
 get('resetPrefs').onclick=()=>{Object.keys(defaults).forEach(k=>localStorage.removeItem(k));setLanguage('en',true);apply()}
 get('done').onclick=()=>changed?window.receive('hide'):page('home')
 window.addEventListener('storage',e=>{if(e.key in defaults)apply()})
 document.addEventListener('studio-language',apply)
 window.addEventListener('focus',apply)
 apply()
 return apply
}
