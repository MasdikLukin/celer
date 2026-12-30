# Файлы и данные в Celer 0.1.2

В Studio откройте **Examples → Files and data**. Шесть [примеров](../Studio/examples) можно запускать повторно. Они создают отдельную временную папку и удаляют свои файлы либо работают в памяти.

## Заметки в текстовом файле

```celer
import std.fs as fs

fs.append("notes.txt", "Hello, Celer!\n")
print(fs.read("notes.txt"))
```

В Studio и при запуске через `celer run` относительные пути отсчитываются от каталога входного файла. Для проекта с `src/main.cel` заметки попадут в `src/notes.txt`. После выполнения Studio обновляет дерево проекта. Автономная программа использует текущий рабочий каталог, если переменная окружения `CELER_ASSETS` не задаёт другой каталог. Это же правило действует для ресурсов Canvas. Функция `path.cwd()` возвращает базовый каталог.

| Вызов | Действие |
|---|---|
| `fs.read(p)`, `fs.read_text(p)` | Прочитать текст целиком |
| `fs.write(p, text)`, `fs.write_text(p, text)` | Создать файл или **заменить содержимое** |
| `fs.append(p, text)` | Дописать без автоматического перевода строки |
| `fs.read_lines(p)`, `fs.write_lines(p, lines)` | Прочитать список строк или записать каждую с LF |
| `fs.read_bytes(p)` | Получить `list[u8]` без преобразования кодировки |
| `fs.write_bytes(p, data)`, `fs.append_bytes(p, data)` | Записать или дописать `list[u8]` либо `list[int]` со значениями 0–255 |
| `fs.exists(p)`, `fs.is_file(p)`, `fs.is_dir(p)` | Проверить наличие и тип |
| `fs.size(p)`, `fs.modified(p)` | Размер файла в байтах и время изменения в секундах Unix |
| `fs.mkdir(p)`, `fs.list_dir(p)` | Создать каталог с родителями или получить отсортированные имена его непосредственных потомков |
| `fs.temp_dir()` | Создать уникальный временный каталог и вернуть его путь. Удаление выполняет программа |
| `fs.copy(a, b)` | Скопировать файл по свободному пути |
| `fs.move(a, b)`, `fs.rename(a, b)` | Перенести или переименовать. Между томами поддерживаются обычные файлы |
| `fs.remove(p)`, `fs.rmdir(p)` | Удалить файл или ссылку, либо пустую папку |

Ошибки доступа, формата и типов данных при исполнении останавливают программу с сообщением в консоли. Запись в существующий файл не является атомарной. Для ценных данных сначала записывайте копию под новым именем.

## Пути

```celer
import std.path as path

let file = path.join("assets", "levels", "start.json")
print(path.parent(file), path.name(file))
print(path.stem(file), path.extension(file))
print(path.with_extension(file, "toml"))
print(path.absolute(file))
```

`join` принимает две или три части. `extension` включает точку. `normalize(p)`, `absolute(p)`, `relative(p, base)` работают с компонентами пути без разрешения символических ссылок. `is_absolute(p)` проверяет форму пути.

## Потоки для больших файлов

```celer
import std.fs as fs

let file = fs.open("notes.txt")
while file.has_next():
    print(file.read_line())
file.close()
```

`fs.open(path, mode="r", buffer_size=65536)` возвращает `fs.File`. Режимы чтения, перезаписи и добавления обозначаются `r`, `w`, `a`. Варианты `rb`, `wb`, `ab` также допустимы. Размер буфера задаётся в байтах от 1 до 67 108 864. Копии дескриптора разделяют позицию и состояние закрытия.

- `has_next()` проверяет наличие следующего байта без сдвига логической позиции. `read_line()` убирает LF или CRLF, сохраняя пустые строки. `read()` возвращает оставшийся текст.
- `read_bytes(count=65536)` возвращает до указанного числа байтов. Последний блок бывает короче. `write_bytes(data)` записывает их без перекодирования.
- `write(text)` и `write_line(text)` отличаются добавлением LF. `tell()` и `seek(offset)` работают в байтах от начала файла. При добавлении запись всегда идёт в конец.
- `flush()` передаёт буфер операционной системе без гарантии физической записи на диск. `close()` завершает запись и закрывает файл. `closed()` сообщает состояние. Для проверки ошибок записи вызывайте `close()` явно.

Строка Celer допускает до 4 000 000 байтов UTF-8 без нулевого байта. Для больших файлов используйте цикл по строкам или блокам. Для произвольных байтов выбирайте бинарные методы. `read_lines()` хранит все строки в памяти. См. [потоки](../Studio/examples/streams.cel) и [бинарные данные](../Studio/examples/binary.cel).

## JSON, TOML и CSV

```celer
import std.json as json

let save = json.object()
save.set("level", 12)
save.set("active", true)
json.write("save.json", save)
let loaded = json.read("save.json")
print(loaded.get("level").as_int())
```

У `std.json` и `std.toml` общий набор операций. `parse(text)` и `stringify(value)` работают в памяти, `read(path)` и `write(path, value)` работают с файлами. Корнем записываемого TOML должна быть таблица. Форматирование и комментарии исходного документа при пересохранении не сохраняются.

- Создавайте объекты через `object()`, массивы через `array()`. Методы `set(key, value)` и `push(value)` принимают строки, числа, логические значения и узлы своего формата.
- `keys()`, `has(key)`, `size()`, `get(key)` и `at(index)` дают доступ к содержимому. **Вложенный узел возвращается как копия**. После изменения верните его в родительский объект через `set()`, как в [примере TOML](../Studio/examples/config.cel).
- `kind()` различает `str`, `int`, `float`, `bool`, `array`, `object`, а также `null` в JSON и `date`, `time`, `datetime` в TOML. Для извлечения значений служат `as_str()`, `as_int()`, `as_float()`, `as_bool()`. Для JSON с глубиной более 256 уровней разбор прерывается.
- `std.csv` использует `list[list[str]]`. Вызовы `parse(text)`, `stringify(rows)`, `read(path)` и `write(path, rows)` принимают необязательный аргумент `delimiter=";"`. По умолчанию используется запятая. Поддерживаются кавычки, удвоенные кавычки и переносы строк внутри ячеек.

Все три парсера загружают документ целиком и используют тот же лимит текста. См. [JSON](../Studio/examples/saves.cel), [CSV](../Studio/examples/tables.cel), [список сигнатур](../compiler/io/api.txt) и [результаты измерений](../benchmarks/io/README.md).

Компилятор поставляется с nlohmann/json 3.11.3 и toml++ 3.4.0. Исходные заголовки и лицензии MIT находятся в [vendor](../compiler/io/vendor). В исполняемый файл подключаются только запрошенные парсеры JSON и TOML.

## Закрытие файла при выходе из блока

```python
import std.fs as fs

try:
    with fs.open("notes.txt") as file:
        print(file.read_line())
except FileNotFoundError:
    print("No notes yet")
except IOError as e:
    print(e.message)
```

Блок with закрывает поток при выходе, в том числе через return или исключение. Если файл открыт отдельно, можно сразу написать `defer file.close()`. [Запускаемый пример](../Studio/examples/recovery.cel) создаёт и удаляет временный каталог.
