const $=id=>document.getElementById(id)
const post=(cmd,id='',args={})=>window.webkit.messageHandlers.studio.postMessage({cmd,id,...args})
let historyData={recent:[],pins:[]}
function page(id){
 $('message').hidden=true
 document.querySelectorAll('section').forEach(e=>e.hidden=e.id!==id)
 document.querySelectorAll('[data-page]').forEach(b=>b.classList.toggle('active',b.dataset.page===id))
 document.querySelector('main').scrollTop=0
 if(id==='wizard')$('name').select()
 if(id==='prefs')settings()
}
const settings=initSettings()
function node(parent,tag,text,cls=''){
 const e=document.createElement(tag);e.className=cls;e.textContent=text;parent.append(e);return e
}
for(const [group,id,title,detail] of [
 ['mathLessons','native_vectors','Native Vectors','Движение и направление'],
 ['mathLessons','matrices','Matrices','Локальные координаты'],
 ['mathLessons','palette','Palette','Смешивание цветов'],
 ['mathLessons','units','Units','Скорость и расстояние'],
 ['mathLessons','health','Health','Свои единицы и диапазоны'],
 ['mathLessons','simulation','Simulation','Свободное падение'],
 ['mathLessons','particles','Particles','Буферы частиц'],
 ['mathLessons','solar_system','Solar System','Вращение векторов'],
 ['mathLessons','bouncing_balls','Bouncing Balls','Упругий удар'],
 ['mathLessons','cube3d','Cube3D','Интерполяция кватернионов'],
 ['expressLessons','pipeline','Цепочки операций','Лямбды и распаковка'],
 ['expressLessons','words','Текст Unicode','Строки и конвейеры'],
 ['expressLessons','toolkit','Библиотеки','Векторы, матрицы и цвета'],
 ['expressLessons','measure','Измерения','Таймер и журнал'],
 ['newLessons','nullable','Значение или null','Безопасный доступ, разбор чисел и сужение типа'],
 ['newLessons','results','Результат или ошибка','Возврат Ok и Err, передача ошибки через ?'],
 ['newLessons','recovery','Исключения и файлы','Закрытие файлов через with и defer, обработка исключений'],
 ['previousLessons','pairs','Пары значений','Возврат нескольких значений и обмен через запятую'],
 ['previousLessons','rounds','Игровые раунды','Циклы repeat и loop, проценты и условия'],
 ['previousLessons','testing','Тесты функций','Запуск отдельных тестов и проверка assert'],
 ['fileLessons','files','Файлы и пути','Текст, копирование и переименование'],
 ['fileLessons','streams','Файловые потоки','Построчное чтение и запись'],
 ['fileLessons','binary','Бинарные данные','Байты и чтение блоками'],
 ['fileLessons','saves','Сохранения в JSON','Вложенные массивы и объекты'],
 ['fileLessons','tables','Таблицы CSV','Ячейки и разделители'],
 ['fileLessons','config','Настройки TOML','Чтение и изменение секций'],
 ['graphics','poster','Рассвет','Простой рисунок из фигур и текста'],
 ['graphics','counter','Счётчик','Окно, кнопки и состояние приложения'],
 ['graphics','orbit','Орбита','Анимация частиц и управление мышью'],
 ['graphics','stage3d','Кинетика','Камера, кубы и управление с клавиатуры'],
 ['graphics','motion','Движение','Изменение текста, объекты и плавные переходы'],
 ['graphics','prism','Призма','Текстуры, OBJ, MTL и прокрутка'],
 ['graphics','sound','Звуковая панель','Звуки, повтор и обработчики кнопок'],
 ['performance','diagnostics','Быстрое исправление','Как проверить подсказки через ⌥Enter'],
 ['performance','dense','Числовые ключи','Обновление и удаление элементов словаря'],
 ['performance','characters','Символы Unicode','Индексы от начала и конца строки'],
 ['modules','math','Математика','Псевдонимы для std.math и sqrt'],
 ['modules','imports','Импорт пакета','Доступ к типам и функциям через имя модуля'],
 ['modules','wildcard','Публичные имена','Импорт через звёздочку'],
 ['modules','src/main','Маршрут','Относительный импорт из geometry.cel'],
 ['modules','src/geometry','Геометрия','Закрытая функция и отдельная точка входа'],
 ['records','structures','Структуры','Поля, именованные аргументы и копии'],
 ['records','methods','Методы','Изменение значения через mut func'],
 ['records','vectors','Векторы','Перегрузка оператора сложения'],
 ['records','colors','Перечисления','Цвета и полный match'],
 ['records','shapes','Варианты с данными','Фигуры и распаковка полей в case'],
 ['collections','lists','Списки','Добавление, удаление, срезы и средний балл'],
 ['collections','arrays','Массивы','Фиксированная длина на примере цвета RGB'],
 ['collections','dictionary','Словари','Подсчёт частоты слов по ключу'],
 ['collections','sets','Множества','Уникальные гости и проверка через in'],
 ['collections','tuples','Кортежи','Возврат и распаковка двух значений'],
 ['collections','comprehensions','Генераторы списков','Фильтр, копирование и сравнение ссылок'],
 ['textLessons','strings','Строки','Unicode, индексы, срезы и многострочный текст'],
 ['textLessons','format','Форматирование','Выражения в строках, точность и системы счисления'],
 ['textLessons','input','Знакомство','Диалог с программой через input()'],
 ['textLessons','calculator','Разделить счёт','Ввод чисел и проверка количества гостей'],
 ['lessons','functions','Функции','Параметры, результат и именованные аргументы'],
 ['lessons','overloads','Перегрузка','Одна функция для чисел и строк, значения по умолчанию'],
 ['lessons','recursion','Рекурсия','Факториал и явная точка входа main()'],
 ['lessons','mutual','Взаимная рекурсия','Проверка чётности двумя функциями'],
 ['lessons','scopes','Области видимости','Локальные переменные и затенение имён'],
 ['basics','hello','Hello, World!','Первая программа без main()'],
 ['basics','arithmetic','Арифметика','Типы, переменные и операторы'],
 ['basics','control','Условия и циклы','Ветвления, диапазоны и match']
]){
 const row=node($(group),'button','','lesson')
 const label=node(row,'span','','text')
 node(label,'b',title)
 node(label,'small',detail)
 node(row,'code',id+'.cel')
 row.onclick=()=>post('sample',id)
}
function render(){
 const {recent,pins}=historyData
 const list=$('list');list.replaceChildren()
 for(const pinned of [true,false]){
   let paths=recent.filter(path=>pins.includes(path)===pinned&&path.toLowerCase().includes($('search').value.toLowerCase()))
   if(!paths.length)continue
   node(list,'h3',pinned?tr('Закреплённые'):tr('Недавние'))
   for(const path of paths){
     let name=path.split('/').pop()||path
     const row=node(list,'div','','item');row.tabIndex=0;row.title=path
     const icon=node(row,'div',name.slice(0,2).toUpperCase(),'badge')
     icon.style.background=['#6741b8','#236b77','#355aaa','#97516b'][name.charCodeAt(0)%4]
     let text=node(row,'div','','text');node(text,'b',name);node(text,'small',path)
     row.oncontextmenu=e=>contextMenu(e,[revealAction(path)])
     row.onclick=()=>post('recent',path)
     row.onkeydown=e=>{if(e.target===row&&e.key==='Enter')row.click()}
     for(const [command,title,symbol] of [['pin',pinned?tr('Открепить'):tr('Закрепить'),pinned?'★':'☆'],['forget',tr('Убрать из списка'),'×']]){
       const b=node(row,'button',symbol,pinned&&command==='pin'?'gold':'');b.title=title;b.onclick=e=>{e.stopPropagation();post(command,path)}
     }
   }
 }
 if(!list.children.length)node(list,'h3',$('search').value?tr('Проекты не найдены'):tr('Создайте проект или откройте папку'))
}
$('docs').onclick=()=>post('documentation')
function receive(cmd,data){
 if(cmd==='contextHelp'||cmd==='docs')return post('documentation')
 if(cmd==='language')return setLanguage(data)
 if(cmd==='history'){historyData=data;$('path').value=data.parent;render()}
 if(cmd==='location')$('path').value=data
 if(cmd==='error'){$('message').textContent=data;$('message').hidden=false}
 if(['home','prefs','wizard'].includes(cmd))page(cmd)
 if(cmd==='new')page('wizard')
 if(cmd==='close')page('home')
 if(['folder','open'].includes(cmd))post(cmd)
}
document.querySelectorAll('[data-page]').forEach(b=>b.onclick=()=>page(b.dataset.page))
$('search').oninput=render
$('new').onclick=()=>page('wizard')
$('cancel').onclick=()=>page('home')
$('browse').onclick=()=>post('browse')
$('folder').onclick=()=>post('folder')
$('kind').onchange=()=>{
 let k=$('kind').value
 $('hello').disabled=['library','canvas','scene'].includes(k);$('hello').checked=k==='console'
 $('details').textContent={canvas:tr('Окно и интерактивные кнопки на Metal'),scene:tr('Вращающиеся кубы и камера на Metal'),library:tr('src/lib.cel · Библиотека с публичной константой VERSION.'),play:tr('src/play.cel · Пример с вычислениями'),empty:tr('src/main.cel · Чистый файл'),console:tr('src/main.cel · Консольное приложение')}[k]
}
$('kind').onchange()
$('form').onsubmit=e=>{e.preventDefault();post('create',$('name').value.trim(),{kind:$('kind').value,hello:String($('hello').checked)})}
window.onkeydown=e=>{if(e.key==='Escape')page('home')}
bindLabels(document.body)
document.addEventListener('studio-language',()=>{render();$('kind').onchange()})
setLanguage(language)
page('home');post('ready')
