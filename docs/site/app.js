'use strict'
const $=s=>document.querySelector(s),{groups,pages,api,version}=DOCS,ids=Object.keys(pages)
const langs=['en','ru','uk'],names=['English','Русский','Українська']
function pref(k,v){try{if(v!=null)localStorage.setItem('celer.docs.'+k,v);return localStorage.getItem('celer.docs.'+k)}catch{}}
let lang,id,section,li,theme=pref('theme')||'dark',results=[],cursor=0
const t=s=>(Array.isArray(s)?s:s.split('|'))[li]??(Array.isArray(s)?s[0]:s)
const esc=s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const url=(slug,part='')=>'#'+lang+'/'+slug+(part?'/'+part:'')
const inline=s=>esc(t(s)).replace(/\x60([^\x60]+)\x60/g,'<code>$1</code>').replace(/\[([^\]]+)\]\((\w+)\)/g,(_,label,key)=>`<a href="${url(key)}">${label}</a>`)
const icons={
search:'M20 20l-5-5 M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0',
sun:'M17 12a5 5 0 1 1-10 0 5 5 0 0 1 10 0 M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1',
moon:'M20 14A9 9 0 0 1 10 3a9 9 0 1 0 10 11Z',
globe:'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0M2 12h20M12 2q-8 10 0 20 8-10 0-20',
next:'M4 12h16m-6-6 6 6-6 6',up:'M6 18 18 6M7 6h11v11',down:'m6 9 6 6 6-6',
menu:'M3 5h18M3 12h18M3 19h18',copy:'M8 8h12v13H8zM15 5V3H4v13h1',
start:'M8 15q3-12 13-12 0 10-12 13ZM10 9H6l-4 4 6 1m7 0v4l-4 4-1-6M6 18l-3 3M16 8l-1 1',
code:'m7 7-5 5 5 5M17 7l5 5-5 5M14 4l-4 16',
book:'M12 6Q8 3 2 5v14q6-2 10 1 4-3 10-1V5q-6-2-10 1v14',
box:'m12 2 9 5v10l-9 5-9-5V7ZM3 7l9 5 9-5m-9 5v10M7.5 4.5l9 5',
studio:'M3 4h18v16H3ZM3 9h18M9 9v11M6 6.5h.1',
stack:'m12 3 10 5-10 5L2 8ZM2 12l10 5 10-5M2 16l10 5 10-5',
download:'M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5',home:'M3 10l9-8 9 8v11h-6v-7H9v7H3Z',
check:'m4 12 5 5L20 6',hash:'M10 3 6 21M18 3l-4 18M4 9h17M3 15h17',
terminal:'m5 6 6 6-6 6m7 0h7',info:'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0M12 11v6M12 7v.1'}
const ic=(key,size=18)=>`<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${icons[key]}"/></svg>`
function header(){
 const hint=t('Search documentation|Поиск по документации|Пошук у документації')
 $('#top').innerHTML=`<button id="menu" aria-label="${t('Menu|Меню|Меню')}">${ic('menu')}</button>
 <a class="brand" href="${url('home')}"><img src="site/mark.svg" alt="">Celer <span>Docs</span></a>
 <span class="version">v${version}</span>
 <button id="find">${ic('search')}<span>${hint}</span><kbd>${/Mac/.test(navigator.platform)?'⌘':'Ctrl'} K</kbd></button>
 <div class="tools"><label>${ic('globe')}<select id="lang" aria-label="${t('Language|Язык|Мова')}">${names.map((n,i)=>`<option value="${langs[i]}" ${i===li?'selected':''}>${n}</option>`).join('')}</select>${ic('down',14)}</label><button id="theme" aria-label="${t('Change theme|Сменить тему|Змінити тему')}">${ic(theme==='dark'?'sun':'moon')}</button></div>`
 $('#theme').onclick=()=>{theme=theme==='dark'?'light':'dark';pref('theme',theme);document.documentElement.dataset.theme=theme;header()}
 $('#lang').onchange=e=>{lang=e.target.value;location.hash=url(id,section)}
 $('#menu').onclick=()=>document.body.classList.toggle('opened')
 $('#find').onclick=search
 $('#query').placeholder=hint
}
const symbols=['start','code','book','box','studio','stack']
function nav(){
 const pane=$('#tree'),y=pane.scrollTop
 const collapsed=[...pane.querySelectorAll('details:not([open])')].map(d=>Number(d.dataset.group))
 pane.innerHTML=groups.map((g,i)=>`<details data-group="${i}" ${collapsed.includes(i)&&pages[id].group!==i?'':'open'}><summary>${ic(symbols[i],17)}${t(g)}${ic('down',14)}</summary>${ids.filter(k=>pages[k].group===i).map(k=>`<a href="${url(k)}" ${id===k?'aria-current="page"':''}>${t(pages[k].title)}</a>`).join('')}</details>`).join('')
 pane.scrollTop=y
 const active=pane.querySelector('[aria-current]')
 if(active.offsetTop<y||active.offsetTop>y+pane.clientHeight-40)pane.scrollTop=active.offsetTop-pane.clientHeight/2
}
function highlight(src){
 return src.split(/(\/\/[^\n]*|"(?:\\.|[^"\\])*"|'[^'\n]*'|\b(?:0x[\da-fA-F]+|\d+(?:\.\d+)?)\b|\b[A-Za-z_]\w*\b)/g).map((s,i)=>{
 if(i%2===0)return esc(s)
 const kind=s.startsWith('//')?'comment':/^['"]/.test(s)?'string':/^\d/.test(s)?'num':/^(let|var|const|func|try|except|raise|with|finally|defer|Result|Option|Some|None|Ok|Err|null|test|assert|repeat|loop|return|if|else|elif|while|for|in|not|and|or|match|case|enum|struct|mut|from|import|as|break|continue|operator|true|false|is)$/.test(s)?'kw':/^(str|char|int|float|bool|list|dict|array|tuple|u8)$|^[A-Z]/.test(s)?'type':/^(print|len|range|input|window|clear|circle|text|frame)$/.test(s)?'fn':''
 return kind?`<span class="${kind}">${esc(s)}</span>`:esc(s)
 }).join('')
}
const snippet=(name,src,out)=>`<div class="snippet"><div class="file">${ic(name==='Terminal'?'terminal':'code',16)}${name}<button class="copy" title="${t('Copy code|Скопировать код|Копіювати код')}">${ic('copy',16)}${t('Copy|Копировать|Копіювати')}</button></div><pre><code>${name==='Terminal'?esc(src):highlight(src)}</code></pre>${out?`<div class="output"><small>${t('Output|Вывод|Вивід')}</small><pre>${esc(out)}</pre></div>`:''}</div>`
const intro=[
 ['bindings','code','Learn the language|Изучить язык|Вивчити мову','Types, functions and data structures.|Типы, функции и структуры данных.|Типи, функції та структури даних.'],
 ['canvas','box','Celer Canvas','Build 2D scenes and 3D games.|Графика, анимация и 3D-игры.|Графіка, анімація й 3D-ігри.'],
 ['studio','studio','Celer Studio','Edit, run and export a project.|Редактор, запуск и экспорт.|Редактор, запуск і експорт.']]
function home(){
 const title=t('A statically typed language with readable syntax, native compilation and built-in graphics.|Язык со статической типизацией, читаемым синтаксисом, нативной компиляцией и встроенной графикой.|Мова зі статичною типізацією, читабельним синтаксисом, нативною компіляцією та вбудованою графікою.')
 return `<section class="hero">
 <div class="orbit" aria-hidden="true"><div class="grid"></div><div class="ring"></div><div class="ring second"></div><img src="site/mark.svg" alt=""></div>
 <div class="heroText"><div class="eyebrow"><i></i>${t('Language documentation|Документация языка|Документація мови')}</div>
 <h1>Celer</h1><div class="slogan">Simple by design. <span>Fast by nature.</span></div>
 <p>${title}</p>
 <div class="actions"><a class="primary" href="${url('start')}">${t('Get started|Начать|Почати')}${ic('next')}</a><a href="${url('examples')}">${ic('code')}${t('Examples|Примеры|Приклади')}</a></div></div></section>
 <h2>${t('Explore Celer|Знакомство с Celer|Знайомство з Celer')}</h2>
 <div class="cards">${intro.map(([k,s,h,p])=>`<a href="${url(k)}"><span>${ic(s,23)}</span>${ic('up',17)}<strong>${t(h)}</strong><p>${t(p)}</p></a>`).join('')}</div>
 <section class="why"><div><h2>${t('Why Celer?|Почему Celer?|Чому Celer?')}</h2>
 <p>${t('Start with one line. Add types where they clarify intent and let the compiler infer the rest. A spelling mistake in a variable can be caught before your program runs.|Начните с одной строки. Укажите типы там, где они помогают понять код. Остальные выведет компилятор. Даже опечатку в имени переменной можно поймать до запуска.|Почніть з одного рядка. Укажіть типи там, де вони допомагають зрозуміти код. Інші виведе компілятор. Навіть описку в імені змінної можна виявити до запуску.')}</p>
 <p>${t('The compiler produces a native executable. Your users can run it without installing Celer. When you want graphics, import Canvas and open a Metal window on macOS.|Компилятор создаёт нативный исполняемый файл. Для запуска пользователю не нужен Celer. А чтобы перейти от консоли к графике на macOS, импортируйте Canvas и откройте окно Metal.|Компілятор створює нативний виконуваний файл. Для запуску користувачеві не потрібен Celer. Щоб перейти від консолі до графіки на macOS, імпортуйте Canvas і відкрийте вікно Metal.')}</p>
 <a href="${url('functions')}">${t('Explore functions|Подробнее о функциях|Докладніше про функції')} →</a></div>
 ${snippet('main.cel','func square(x: int) = x * x\n\nfor i in 1..=3:\n    print("{i}² = {square(i)}")','1² = 1\n2² = 4\n3² = 9')}</section>
 <h2>${t('Where Celer is going|Куда движется Celer|Куди рухається Celer')}</h2>
 <p>${t('Celer is experimental. The public preview is available on GitHub. Classes, interfaces and better memory management follow on the roadmap.|Celer пока экспериментальный. На GitHub доступна предварительная версия. Дальше в планах классы, интерфейсы и развитие управления памятью.|Celer поки експериментальний. На GitHub доступна попередня версія. Далі у планах класи, інтерфейси й розвиток керування пам’яттю.')}</p>
 <a href="${url('roadmap')}">${t(pages.roadmap.title)} →</a>`
}
const tables={
keys:[['⌘ Enter','Run or stop|Запуск или остановка|Запуск або зупинка'],['⌥ Enter','Quick fix|Быстрое исправление|Швидке виправлення'],['⌘ P','Find file|Найти файл|Знайти файл'],['⇧ ⌘ F','Search project|Поиск по проекту|Пошук у проєкті'],['⇧ ⌘ E','Split editor|Разделить редактор|Розділити редактор'],['⌘ /','Toggle comment|Переключить комментарий|Перемкнути коментар']],
platforms:[['macOS · arm64','Mach-O · Metal'],['Windows · x86-64','EXE · OpenGL'],['Linux · x86-64','ELF · glibc · OpenGL']],
input:[['Press|Нажатие|Натискання','pressed("space")','mouse_pressed(0)'],['Hold|Удержание|Утримання','key("space")','mouse_down(0)'],['Release|Отпускание|Відпускання','released("space")','mouse_released(0)']],
roadmap:[
 [version,'Current experimental build|Текущая экспериментальная сборка|Поточна експериментальна збірка'],
 ['0.1.3','Native math and units|Нативная математика и единицы|Нативна математика й одиниці'],
 ['0.1.2','Pipelines, libraries and OpenGL|Конвейеры, библиотеки и OpenGL|Конвеєри, бібліотеки та OpenGL'],
 ['0.1.1','Optional values and error handling|Необязательные значения и обработка ошибок|Необов’язкові значення й обробка помилок'],
 ['0.1.0','Public preview on GitHub|Публичная версия на GitHub|Публічна версія на GitHub'],
 ['0.2.0','Classes and interfaces|Классы и интерфейсы|Класи та інтерфейси'],
 ['0.3.0','Memory management and ARC|Управление памятью и ARC|Керування пам’яттю й ARC'],
 ['0.4.0','Generics, errors and nullable types|Обобщения, ошибки и nullable-типы|Узагальнення, помилки й nullable-типи'],
 ['0.5.0','Library expansion and C FFI|Расширение библиотеки и C FFI|Розширення бібліотеки та C FFI'],
 ['0.6.0','Packages, LSP and VS Code|Пакеты, LSP и VS Code|Пакунки, LSP та VS Code'],
 ['0.7.0','Threads and async|Многопоточность и асинхронность|Багатопотоковість та асинхронність'],
 ['0.8.0','Metaprogramming|Метапрограммирование|Метапрограмування'],
 ['0.9.0','Optimization and platform support|Оптимизация и поддержка платформ|Оптимізація та підтримка платформ'],
 ['1.0.0','First stable release|Первая стабильная версия|Перша стабільна версія']]}
function extra(key){
 if(tables[key])return `<div class="table"><table>${tables[key].map(r=>'<tr>'+r.map(c=>`<td>${esc(t(c))}</td>`).join('')+'</tr>').join('')}</table></div>`
 if(key==='preview')return '<img class="preview" src="site/counter.png" alt="Canvas">'
 const img=key.endsWith('D')?`<img class="game" src="site/${key}.png" alt="${key}">`:''
 return `${img}<a class="download" href="site/${key}.zip" download>${ic('download')}${t('Download|Скачать|Завантажити')} ${key}.zip</a>`
}
function entries([,module,filter]){
 return api[module].filter(line=>!filter||(filter.startsWith('!')?!line.startsWith(filter.slice(1)):line.startsWith(filter)))
}
const anchor=(i,j)=>'s'+i+(j===undefined?'':'-'+j)
const hash=(a)=>`<a class="hash" href="${url(id,a)}" aria-label="${t('Section link|Ссылка на раздел|Посилання на розділ')}">${ic('hash',15)}</a>`
function article(){
 const page=pages[id],pos=ids.indexOf(id),toc=[]
 const blocks=page.blocks.map((b,i)=>{
 const [k,v]=b,a=anchor(i)
 if(k==='h'){toc.push([a,t(v)]);return `<h2 id="${a}">${esc(t(v))}${hash(a)}</h2>`}
 if(k==='code')return `<div id="${a}">${snippet(...b.slice(1))}</div>`
 if(k==='extra')return extra(v)
 if(k==='api')return `<div class="api">${entries(b).map((s,j)=>`<div id="${anchor(i,j)}"><code>${highlight(s)}</code>${hash(anchor(i,j))}</div>`).join('')}</div>`
 if(k==='note')return `<aside>${ic('info')}<div>${inline(v)}</div></aside>`
 return `<p>${inline(v)}</p>`
 }).join('')
 return `<article><div class="crumb"><a href="${url('home')}">${ic('home',16)}</a> / ${t(groups[page.group])} / <span>${t(page.title)}</span></div>
 <h1>${t(page.title)}</h1>${blocks}<footer>${[pos-1,pos+1].map(n=>ids[n]?`<a href="${url(ids[n])}"><small>${n<pos?t('← Previous|← Назад|← Назад'):t('Next →|Далее →|Далі →')}</small>${t(pages[ids[n]].title)}</a>`:'').join('')}</footer></article>
 ${toc.length?`<div id="toc"><strong>${t('On this page|На этой странице|На цій сторінці')}</strong>${toc.map(([a,h])=>`<a href="${url(id,a)}">${h}</a>`).join('')}</div>`:''}`
}
function track(){
 let active
 document.querySelectorAll('#toc a').forEach(a=>{
 const el=document.getElementById(a.hash.split('/')[2])
 a.classList.remove('current')
 if(el.getBoundingClientRect().top<155||!active)active=a
 })
 active?.classList.add('current')
}
function render(){
 const [code,slug,part]=location.hash.slice(1).split('/')
 lang=langs.includes(code)?code:langs.includes(pref('lang'))?pref('lang'):'en'
 li=langs.indexOf(lang);pref('lang',lang)
 id=ids.includes(slug)?slug:'home'
 section=/^s\d+(-\d+)?$/.test(part)?part:''
 document.documentElement.lang=lang
 document.documentElement.dataset.theme=theme
 document.title=t(pages[id].title)+' · Celer Docs'
 document.body.classList.remove('opened')
 header();nav()
 const main=$('#main')
 main.className=id==='home'?'home':'reading'
 main.innerHTML=id==='home'?home():article()
 const dest=document.getElementById(section)
 if(dest){dest.classList.add('target');dest.scrollIntoView()}else window.scrollTo(0,0)
 track()
}
function lookup(){
 const q=$('#query').value.toLowerCase().trim(),hits=[]
 for(const key of ids){
 const p=pages[key],title=t(p.title)
 function add(text,a,rank){
 const h=text.toLowerCase(),at=h.indexOf(q)
 if(at<0)return
 const line=text.split('\n').find(x=>x.toLowerCase().includes(q))||text
 hits.push({title,key,a,line,score:rank+(h===q?20:at===0?10:0)})
 }
 add(title,'',80)
 if(!q)continue
 let a=''
 p.blocks.forEach((b,i)=>{
 const [k,v]=b
 if(k==='h'){a=anchor(i);add(t(v),a,60)}
 if(k==='api')entries(b).forEach((s,j)=>add(s,anchor(i,j),70))
 if(k==='p'||k==='note')add(t(v).replaceAll('\x60',''),a,30)
 if(k==='code')add(b[2],a,40)
 if(k==='extra'&&tables[v])tables[v].forEach(r=>add(r.map(t).join(' · '),a,35))
 })
 }
 results=hits.sort((a,b)=>b.score-a.score).slice(0,65)
 cursor=0
 $('#results').innerHTML=results.map(({key,title,line,a},i)=>`<a href="${url(key,a)}" class="${i?'':'focus'}"><small>${t(groups[pages[key].group])} / ${title}</small><span>${esc(line)}</span></a>`).join('')||`<p>${t('No results. Try a shorter query.|Ничего не найдено. Сократите запрос.|Нічого не знайдено. Скоротіть запит.')}</p>`
 $('#results').scrollTop=0
}
function search(){
 $('#query').value='';lookup();$('#search').showModal();$('#query').focus()
}
$('#query').oninput=lookup
$('#query').onkeydown=e=>{
 if(e.key==='Enter'){e.preventDefault();$('#results .focus')?.click()}
 if(!results.length||!['ArrowDown','ArrowUp'].includes(e.key))return
 e.preventDefault()
 cursor=(cursor+(e.key==='ArrowDown'?1:-1)+results.length)%results.length
 $('#results .focus').classList.remove('focus')
 const link=$('#results').children[cursor]
 link.classList.add('focus');link.scrollIntoView({block:'nearest'})
}
document.addEventListener('keydown',e=>{
 if((e.key.toLowerCase()==='k'&&(e.ctrlKey||e.metaKey))||(e.key==='/'&&!$('#search').open)){e.preventDefault();search()}
 if(e.key==='Escape')document.body.classList.remove('opened')
})
document.addEventListener('click',async e=>{
 const link=e.target.closest('a')
 if(link||e.target.id==='shade')document.body.classList.remove('opened')
 if(link?.hash){
 $('#search').close()
 if(link.hash===location.hash){e.preventDefault();render()}
 }
 if(e.target===$('#search'))$('#search').close()
 const b=e.target.closest('.copy')
 if(!b)return
 const code=b.closest('.snippet').querySelector('pre code')
 try{await navigator.clipboard.writeText(code.textContent)}
 catch{
 const sel=getSelection(),range=document.createRange()
 range.selectNodeContents(code);sel.removeAllRanges();sel.addRange(range)
 if(!document.execCommand('copy'))return
 sel.removeAllRanges()
 }
 b.innerHTML=ic('check',16)+t('Copied|Скопировано|Скопійовано')
 setTimeout(()=>b.innerHTML=ic('copy',16)+t('Copy|Копировать|Копіювати'),1500)
})
window.addEventListener('hashchange',render)
window.addEventListener('scroll',track,{passive:true})
render()
