const DOCS={
 "groups": [
  [
   "Start here",
   "Начало работы",
   "Початок роботи"
  ],
  [
   "Language",
   "Язык",
   "Мова"
  ],
  [
   "Standard library",
   "Стандартная библиотека",
   "Стандартна бібліотека"
  ],
  [
   "Celer Canvas",
   "Celer Canvas",
   "Celer Canvas"
  ],
  [
   "Celer Studio",
   "Celer Studio",
   "Celer Studio"
  ],
  [
   "Resources",
   "Материалы",
   "Матеріали"
  ]
 ],
 "pages": {
  "home": {
   "title": [
    "Overview",
    "Обзор",
    "Огляд"
   ],
   "group": 0,
   "blocks": []
  },
  "start": {
   "title": [
    "Quick start",
    "Быстрый старт",
    "Швидкий старт"
   ],
   "group": 0,
   "blocks": [
    [
     "p",
     [
      "Write your first program in Studio, then turn it into a tiny ticket calculator.",
      "Напишем первую программу в Studio и превратим её в калькулятор стоимости билетов.",
      "Напишемо першу програму у Studio і перетворимо її на калькулятор вартості квитків."
     ]
    ],
    [
     "h",
     [
      "Windows and Linux",
      "Windows и Linux",
      "Windows і Linux"
     ]
    ],
    [
     "p",
     [
      "Extract the entire archive. Launch Celer Studio.exe on Windows or celer-studio on Linux. Use Ctrl+Enter to run. Keep the compiler and ziglang folders together.",
      "Распакуйте весь архив. Запустите Celer Studio.exe в Windows или celer-studio в Linux. Запуск кода — Ctrl+Enter. Храните компилятор рядом с папкой ziglang.",
      "Розпакуйте весь архів. Запустіть Celer Studio.exe у Windows або celer-studio у Linux. Запуск коду — Ctrl+Enter. Зберігайте компілятор поряд із текою ziglang."
     ]
    ],
    [
     "h",
     [
      "Set up your Mac",
      "Подготовка Mac",
      "Підготовка Mac"
     ]
    ],
    [
     "p",
     [
      "Use an Apple Silicon Mac with Xcode Command Line Tools. Studio includes the Celer compiler. If you have the repository instead of the app, install Rust with Cargo and run these commands from the project root.",
      "Понадобится Mac с Apple Silicon и Xcode Command Line Tools. В Studio уже есть компилятор Celer. Если у вас исходники, установите Rust с Cargo и выполните команды из корня репозитория.",
      "Потрібен Mac з Apple Silicon та Xcode Command Line Tools. Компілятор Celer входить до Studio. Якщо у вас вихідний код, установіть Rust із Cargo й виконайте команди з кореня репозиторію."
     ]
    ],
    [
     "code",
     "Terminal",
     "bash Studio/build.sh\nopen \"Studio/Celer Studio.app\"",
     ""
    ],
    [
     "h",
     [
      "Hello, Celer!",
      "Hello, Celer!",
      "Hello, Celer!"
     ]
    ],
    [
     "p",
     [
      "Create a console project named Tickets. Open `src/main.cel`, replace its contents and press ⌘ Enter. The console appears below the editor.",
      "Создайте консольный проект Tickets. Откройте `src/main.cel`, замените содержимое и нажмите ⌘ Enter. Под редактором появится консоль.",
      "Створіть консольний проєкт Tickets. Відкрийте `src/main.cel`, замініть вміст і натисніть ⌘ Enter. Під редактором з’явиться консоль."
     ]
    ],
    [
     "code",
     "main.cel",
     "print(\"Hello, Celer!\")",
     "Hello, Celer!"
    ],
    [
     "h",
     [
      "Calculate the total",
      "Считаем стоимость",
      "Рахуємо вартість"
     ]
    ],
    [
     "p",
     [
      "Replace the greeting with this program. Change `count` to 4 and run it again. The total should change to 48.",
      "Замените приветствие этой программой. Измените `count` на 4 и запустите ещё раз. Должно получиться 48.",
      "Замініть привітання цією програмою. Змініть `count` на 4 і запустіть знову. Має вийти 48."
     ]
    ],
    [
     "code",
     "main.cel",
     "const PRICE = 12\nvar count: int = 3\nlet total = PRICE * count\nprint(\"Total = {total}\")",
     "Total = 36"
    ],
    [
     "note",
     [
      "You can start with a single statement. Add `func main()` when you want an explicit entry point.",
      "Начать можно с одной инструкции. Добавьте `func main()`, когда понадобится явная точка входа.",
      "Почати можна з однієї інструкції. Додайте `func main()`, коли знадобиться явна точка входу."
     ]
    ]
   ]
  },
  "cli": {
   "title": [
    "Command line",
    "Командная строка",
    "Командний рядок"
   ],
   "group": 0,
   "blocks": [
    [
     "p",
     [
      "Use the same compiler as Studio for scripts and repeatable builds.",
      "Для скриптов и повторяемых сборок подходит тот же компилятор, что и в Studio.",
      "Для скриптів і повторюваних збірок підходить той самий компілятор, що й у Studio."
     ]
    ],
    [
     "h",
     [
      "Build from source",
      "Сборка из исходников",
      "Збірка з вихідного коду"
     ]
    ],
    [
     "p",
     [
      "From the repository root, build the release binary and add it to this shell session.",
      "Из корня репозитория соберите релизный бинарник и добавьте его каталог в PATH текущего терминала.",
      "З кореня репозиторію зберіть релізний файл і додайте його каталог до PATH поточного термінала."
     ]
    ],
    [
     "code",
     "Terminal",
     "cargo build --release --offline\nexport PATH=\"$PWD/target/release:$PATH\"\nceler version",
     ""
    ],
    [
     "h",
     [
      "Check, run, build",
      "Проверка, запуск, сборка",
      "Перевірка, запуск, збірка"
     ]
    ],
    [
     "p",
     [
      "In your project directory, `check` validates source without launching the program. `run` builds a temporary executable. `build` keeps it in the working directory under `build/`.",
      "В папке проекта `check` проверяет код без запуска. Команда `run` создаёт временную программу, а `build` сохраняет её в каталоге `build/` текущей папки.",
      "У папці проєкту `check` перевіряє код без запуску. Команда `run` створює тимчасову програму, а `build` зберігає її в каталозі `build/` поточної папки."
     ]
    ],
    [
     "code",
     "Terminal",
     "celer check src/main.cel\nceler run src/main.cel\nceler build src/main.cel\n./build/main",
     ""
    ],
    [
     "note",
     [
      "`celer analyze` prints machine-readable hints for Studio. To distribute assets with a program use [Project export](export).",
      "Команда `celer analyze` выводит служебные подсказки для Studio. Для упаковки ресурсов используйте [экспорт проекта](export).",
      "Команда `celer analyze` виводить службові підказки для Studio. Для пакування ресурсів використовуйте [експорт проєкту](export)."
     ]
    ]
   ]
  },
  "bindings": {
   "title": [
    "Variables & types",
    "Переменные и типы",
    "Змінні й типи"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "A binding gets a static type when it is declared. Inference lets you omit that type when the initial value makes it clear.",
      "Тип переменной определяется при объявлении. Его можно опустить, если компилятор выводит тип из начального значения.",
      "Тип змінної визначається під час оголошення. Його можна пропустити, якщо компілятор виводить тип із початкового значення."
     ]
    ],
    [
     "h",
     [
      "var · let · const",
      "var · let · const",
      "var · let · const"
     ]
    ],
    [
     "p",
     [
      "Use `var` for reassignment, `let` for a single binding and `const` for a value known at compile time. An uninitialized variable needs a type and must be assigned before reading.",
      "Используйте `var` для повторного присваивания, `let` для однократного и `const` для значения, известного при компиляции. Без начального значения укажите тип и присвойте значение до чтения.",
      "Використовуйте `var` для повторного присвоєння, `let` для одноразового та `const` для значення, відомого під час компіляції. Без початкового значення вкажіть тип і присвойте значення до читання."
     ]
    ],
    [
     "code",
     "main.cel",
     "const LIMIT = 100\nvar score: int\nscore = 76\nlet passed = score >= LIMIT div 2\nprint(score, passed)",
     "76 true"
    ],
    [
     "h",
     [
      "Scalar types",
      "Скалярные типы",
      "Скалярні типи"
     ]
    ],
    [
     "p",
     [
      "`int` and `float` are 64-bit. Choose `i8` through `i128`, `u8` through `u128`, or `f32` and `f64` for explicit widths. Use `bool` for truth values, `char` for one Unicode scalar, and `str` for text.",
      "У `int` и `float` 64 бита. Для явной разрядности есть `i8`–`i128`, `u8`–`u128`, `f32` и `f64`. Используйте `bool` для логики, `char` для одного символа Unicode и `str` для текста.",
      "У `int` і `float` 64 біти. Для явної розрядності є `i8`–`i128`, `u8`–`u128`, `f32` та `f64`. Використовуйте `bool` для логіки, `char` для одного символу Unicode і `str` для тексту."
     ]
    ],
    [
     "code",
     "main.cel",
     "let channel: u8 = 255\nlet mark: char = '✓'\nlet title: str = \"Ready\"\nprint(mark, title, channel)",
     "✓ Ready 255"
    ],
    [
     "note",
     [
      "A new value cannot change the type of a `var`. Implicit numeric conversions must preserve precision.",
      "Повторное присваивание не меняет тип `var`. Неявные числовые преобразования должны сохранять точность.",
      "Повторне присвоєння не змінює тип `var`. Неявні числові перетворення мають зберігати точність."
     ]
    ]
   ]
  },
  "express": {
   "title": [
    "Pipelines and lambdas",
    "Конвейеры и лямбды",
    "Конвеєри й лямбди"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "A one-argument lambda takes its parameter type from the call. In `x => x * factor`, factor is read from the surrounding scope. Bind a lambda with let or write it inside a method call. The current version specializes named lambdas at use sites. They cannot be stored in a collection or returned from a function.",
      "Тип аргумента лямбды определяется при вызове. В `x => x * factor` значение factor берётся из внешней области. Запишите лямбду через let или внутри вызова метода. Именованные лямбды компилируются для типов в местах вызова. Их пока нельзя хранить в коллекциях или возвращать из функции.",
      "Тип аргументу лямбди визначається під час виклику. У `x => x * factor` значення factor береться із зовнішньої області. Запишіть лямбду через let або всередині виклику методу. Іменовані лямбди компілюються для типів у місцях виклику. Їх поки не можна зберігати в колекціях чи повертати з функції."
     ]
    ],
    [
     "code",
     "pipeline.cel",
     "// Filter and map are fused into the loop that computes the sum.\nlet factor = 10\nlet scale = x => x * factor\nlet numbers = [1, 2, 3, 4, 5, 6]\nlet result = numbers\n    .filter(x => x % 2 == 0)\n    .map(scale)\n    .sum()\nprint(result)\nlet first, *middle, last = numbers\nvar data = [...middle, first, last]\ndata.sort_by(x => -x)\nprint(data, data.average(), data.find(x => x < 4))\nprint(data.chunk(2).flatten())",
     "120\n[6, 5, 4, 3, 2, 1] 3.5 3\n[6, 5, 4, 3, 2, 1]"
    ],
    [
     "p",
     [
      "Consecutive filter and map steps run per element in one loop. A final sum avoids allocating a list. Avoid changing the input while iterating. Use `*middle` for a rest binding and `...items` to copy elements into a new list.",
      "Последовательные filter и map обрабатывают каждый элемент за один проход. Завершающий sum позволяет обойтись без промежуточного списка. Не меняйте исходный список при обходе. Запись `*middle` собирает остаток, а `...items` копирует элементы в новый список.",
      "Послідовні filter і map обробляють кожен елемент за один прохід. Завершальний sum дозволяє обійтися без проміжного списку. Не змінюйте вхідний список під час обходу. Запис `*middle` збирає решту, а `...items` копіює елементи до нового списку."
     ]
    ],
    [
     "h",
     [
      "List methods",
      "Методы списков",
      "Методи списків"
     ]
    ],
    [
     "p",
     [
      "`sort()`, `sort_by(f)`, `reverse()`, `shuffle()` and `insert(i, x)` change the list. `unique()`, `chunk(n)`, `flatten()` and `zip(other)` create lists. `first()`, `last()`, `min()`, `max()` and `find(f)` return optional values. Use `any(f)`, `all(f)` and `count(f)` with boolean predicates. An empty average returns 0.0.",
      "Методы `sort()`, `sort_by(f)`, `reverse()`, `shuffle()` и `insert(i, x)` меняют список. `unique()`, `chunk(n)`, `flatten()` и `zip(other)` создают списки. `first()`, `last()`, `min()`, `max()` и `find(f)` возвращают необязательные значения. В `any(f)`, `all(f)` и `count(f)` передавайте условие. Среднее пустого списка равно 0.0.",
      "Методи `sort()`, `sort_by(f)`, `reverse()`, `shuffle()` та `insert(i, x)` змінюють список. `unique()`, `chunk(n)`, `flatten()` і `zip(other)` створюють списки. `first()`, `last()`, `min()`, `max()` та `find(f)` повертають необов’язкові значення. У `any(f)`, `all(f)` і `count(f)` передавайте умову. Середнє порожнього списку дорівнює 0.0."
     ]
    ],
    [
     "h",
     [
      "String pipelines",
      "Строковые конвейеры",
      "Рядкові конвеєри"
     ]
    ],
    [
     "p",
     [
      "Each pipeline step takes the previous value as its only argument. Case conversion uses Unicode scalar mappings without locale rules. The trim method strips ASCII whitespace. A non-null test can guard the right side of and.",
      "Каждая ступень принимает предыдущее значение как единственный аргумент. Регистр меняется по таблицам Unicode без правил конкретного языка. Метод trim удаляет пробельные символы ASCII. Проверка на null позволяет безопасно вычислить правую часть and.",
      "Кожен крок приймає попереднє значення як єдиний аргумент. Регістр змінюється за таблицями Unicode без правил конкретної мови. Метод trim видаляє пробільні символи ASCII. Перевірка на null дозволяє безпечно обчислити праву частину and."
     ]
    ],
    [
     "code",
     "words.cel",
     "// Normalize a display name and validate optional input.\nlet value = \"  ПРИВІТ  \"\n    |> trim\n    |> lower\n    |> capitalize\nprint(value)\nprint(\"one,two,three\".replace(\"two\", \"2\").split(\",\"))\nlet name: str? = \"Celer\"\nif name != null and name.len() > 3:\n    print(name.upper().repeat(2))",
     "Привіт\n[one, 2, three]\nCELERCELER"
    ]
   ]
  },
  "toolkit": {
   "title": [
    "Standard modules",
    "Стандартные модули",
    "Стандартні модулі"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "These modules are bundled with the compiler. Use radians for rotations, degrees for HSV hue and values between zero and one for saturation and brightness. Matrices store rows. Regular expressions operate on UTF-8 bytes.",
      "Эти модули входят в компилятор. Для вращений используйте радианы, для тона HSV — градусы, для насыщенности и яркости — значения от нуля до единицы. Матрицы хранят строки. Регулярные выражения работают с байтами UTF-8.",
      "Ці модулі входять до компілятора. Для обертання використовуйте радіани, для тону HSV — градуси, для насиченості та яскравості — значення від нуля до одиниці. Матриці зберігають рядки. Регулярні вирази працюють із байтами UTF-8."
     ]
    ],
    [
     "code",
     "toolkit.cel",
     "// A reproducible roll, a 2D transform and a colour palette.\nimport std.random as rng\nimport std.color as color\nimport std.vector as v\nimport std.matrix as m\nimport std.regex as re\nimport std.datetime as dt\nrng.seed(42)\nprint(rng.int(1, 6))\nprint(color.hex(color.mix(0x000000, 0xFFFFFF, 0.5)))\nprint(m.transform(m.translate(3.0, 4.0), v.vec3(1.0, 2.0, 1.0)))\nprint(re.matches(\"[a-z]+\", \"celer\"))\nprint(dt.format(1700000000.0, \"%Y\"))",
     "1\n#808080\n[4.0, 6.0, 1.0]\ntrue\n2023"
    ],
    [
     "h",
     [
      "Benchmarking",
      "Измерение скорости",
      "Вимірювання швидкості"
     ]
    ],
    [
     "p",
     [
      "Run `celer bench measure.cel` or select Run → Run benchmark. The program runs ten times with empty input. One warmup is excluded. Timings include process startup and exclude compilation. Use a side-effect-free program. For a smaller section, use a monotonic timer.",
      "Запустите `celer bench measure.cel` или выберите «Запуск → Запустить бенчмарк». Программа выполняется десять раз с пустым вводом. Первый прогрев исключается. Время включает запуск процесса и исключает компиляцию. Выбирайте программу без побочных эффектов. Для отдельного участка используйте монотонный таймер.",
      "Виконайте `celer bench measure.cel` або виберіть «Запуск → Запустити бенчмарк». Програма виконується десять разів із порожнім вводом. Перший прогрів відкидається. Час включає запуск процесу й виключає компіляцію. Вибирайте програму без побічних ефектів. Для окремої ділянки використовуйте монотонний таймер."
     ]
    ],
    [
     "code",
     "measure.cel",
     "// Use celer bench measure.cel to measure the entire process.\nimport std.time as time\nimport std.os as os\nimport std.log as log\nimport std.uuid as uuid\nlet timer = time.start()\nvar total = 0\nfor i in range(1000000):\n    total += i % 13\nprint(total, timer.ms(), \"ms\")\nlog.info(os.name())\nprint(uuid.v4())",
     "5999994 0.656542 ms\n5827f639-9c25-451f-aaac-52005b4f0456"
    ],
    [
     "h",
     [
      "std.random",
      "std.random",
      "std.random"
     ]
    ],
    [
     "api",
     "random"
    ],
    [
     "h",
     [
      "std.time",
      "std.time",
      "std.time"
     ]
    ],
    [
     "api",
     "time"
    ],
    [
     "h",
     [
      "std.datetime",
      "std.datetime",
      "std.datetime"
     ]
    ],
    [
     "api",
     "datetime"
    ],
    [
     "h",
     [
      "std.os",
      "std.os",
      "std.os"
     ]
    ],
    [
     "api",
     "os"
    ],
    [
     "h",
     [
      "std.regex",
      "std.regex",
      "std.regex"
     ]
    ],
    [
     "api",
     "regex"
    ],
    [
     "h",
     [
      "std.color",
      "std.color",
      "std.color"
     ]
    ],
    [
     "api",
     "color"
    ],
    [
     "h",
     [
      "std.vector",
      "std.vector",
      "std.vector"
     ]
    ],
    [
     "api",
     "vector"
    ],
    [
     "h",
     [
      "std.matrix",
      "std.matrix",
      "std.matrix"
     ]
    ],
    [
     "api",
     "matrix"
    ],
    [
     "h",
     [
      "std.log",
      "std.log",
      "std.log"
     ]
    ],
    [
     "api",
     "log"
    ],
    [
     "h",
     [
      "std.uuid",
      "std.uuid",
      "std.uuid"
     ]
    ],
    [
     "api",
     "uuid"
    ]
   ]
  },
  "nullable": {
   "title": [
    "Optional values",
    "Необязательные значения",
    "Необов’язкові значення"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Use `T?` or `Option[T]` for a value that can be missing. Write `null` or `None` for absence and `Some(x)` or simply `x` for a value. Zero, false and empty strings are present values.",
      "Типы `T?` и `Option[T]` допускают отсутствие значения. Для отсутствия пишите `null` или `None`, для значения — `Some(x)` или просто `x`. Ноль, false и пустая строка считаются значениями.",
      "Типи `T?` і `Option[T]` допускають відсутність значення. Пишіть `null` або `None` для відсутності та `Some(x)` або просто `x` для значення. Нуль, false й порожній рядок вважаються значеннями."
     ]
    ],
    [
     "code",
     "nullable.cel",
     "// Parse once and supply a default only when needed.\nvar name: str? = null\nprint(name?.upper() ?? \"Guest\")\nname ??= \"Celer\"\nif name != null:\n    print(name.upper())\n\nlet ages = [\"24\", \"unknown\"]\nprint(int.parse(ages?[0] ?? \"\") ?? 18)\nprint(float.parse(\"3.14\") ?? 0.0)\nprint(ages?[9] ?? \"Missing\")",
     "Guest\nCELER\n24\n3.14\nMissing"
    ],
    [
     "h",
     [
      "Narrowing",
      "Сужение типа",
      "Звуження типу"
     ]
    ],
    [
     "p",
     [
      "A comparison with null narrows the type in the guarded branch. Use a new check after reassignment.",
      "Сравнение с null сужает тип внутри защищённой ветви. После присваивания повторите проверку.",
      "Порівняння з null звужує тип усередині захищеної гілки. Після присвоєння повторіть перевірку."
     ]
    ],
    [
     "p",
     [
      "Use `?.` to skip a member access on null. Use `?[i]` for lists, arrays, strings or dictionaries. Missing keys and out-of-range indices yield null. Negative indices count from the end. The right side of `??` and `??=` runs only on null. The latter also updates the variable.",
      "Оператор `?.` пропускает обращение к полю или методу при null. Для списков, массивов, строк и словарей есть `?[i]`. Отсутствующий ключ и выход за границы дают null. Отрицательные индексы считаются с конца. Правая часть `??` и `??=` вычисляется только при null. Второй оператор также обновляет переменную.",
      "Оператор `?.` пропускає звернення до поля або методу за null. Для списків, масивів, рядків і словників є `?[i]`. Відсутній ключ і вихід за межі дають null. Від’ємні індекси рахуються з кінця. Права частина `??` і `??=` обчислюється лише за null. Другий оператор також оновлює змінну."
     ]
    ],
    [
     "p",
     [
      "`int.parse(s)` and `float.parse(s)` return null for invalid numbers. Test with `is_some()` or `is_none()`. Calling `unwrap()` on null raises ValueError.",
      "При неверном числе `int.parse(s)` и `float.parse(s)` возвращают null. Проверяйте наличие через `is_some()` и `is_none()`. Вызов `unwrap()` на null вызывает ValueError.",
      "За хибного числа `int.parse(s)` і `float.parse(s)` повертають null. Перевіряйте наявність через `is_some()` і `is_none()`. Виклик `unwrap()` для null спричиняє ValueError."
     ]
    ]
   ]
  },
  "results": {
   "title": [
    "Returning errors",
    "Возврат ошибок",
    "Повернення помилок"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Declare `Result[T, E]` on the function or variable so the compiler knows both types. Construct `Ok(value)` or `Err(reason)`. Check `is_ok()` or `is_err()` before reading `unwrap()` or `unwrap_err()`.",
      "Укажите `Result[T, E]` у функции или переменной, чтобы компилятор знал оба типа. Верните `Ok(value)` или `Err(reason)`. Проверьте `is_ok()` или `is_err()` перед чтением `unwrap()` или `unwrap_err()`.",
      "Укажіть `Result[T, E]` у функції або змінної, щоб компілятор знав обидва типи. Поверніть `Ok(value)` або `Err(reason)`. Перевірте `is_ok()` або `is_err()` перед читанням `unwrap()` або `unwrap_err()`."
     ]
    ],
    [
     "code",
     "results.cel",
     "// Keep invalid input separate from a successful zero.\nfunc ratio(a: float, b: float) -> Result[float, str]:\n    if b == 0.0:\n        return Err(\"Zero denominator\")\n    return Ok(a / b)\n\nfunc percent(a: float, b: float) -> Result[float, str]:\n    let r = ratio(a, b)?\n    return Ok(r * 100.0)\n\nfunc next_id(raw: str) -> Option[int]:\n    return Some(int.parse(raw)? + 1)\n\nprint(percent(1.0, 4.0))\nprint(percent(1.0, 0.0))\nprint(next_id(\"41\") ?? 0)\nprint(next_id(\"bad\") ?? 0)",
     "Ok(25.0)\nErr(Zero denominator)\n42\n0"
    ],
    [
     "p",
     [
      "Postfix `?` extracts the value or returns early with null or Err. Both results must use the same error type. For a direct file call like `fs.read(path)?`, return `Result[T, str]` to forward the error message.",
      "Постфиксный `?` извлекает значение или досрочно возвращает null либо Err. Типы ошибок должны совпадать. Для прямого вызова `fs.read(path)?` укажите результат функции `Result[T, str]`, чтобы передать текст ошибки.",
      "Постфіксний `?` дістає значення або достроково повертає null чи Err. Типи помилок мають збігатися. Для прямого виклику `fs.read(path)?` укажіть результат функції `Result[T, str]`, щоб передати текст помилки."
     ]
    ]
   ]
  },
  "recovery": {
   "title": [
    "Exceptions and cleanup",
    "Исключения и ресурсы",
    "Винятки та ресурси"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Use `with` to close a file when leaving its block. `defer` schedules a call at block exit, in reverse order. Arguments are read at exit. `finally` runs after the handler, even on return. If cleanup also fails while an error escapes, the original error wins.",
      "Блок `with` закрывает файл на выходе. Вызовы `defer` выполняются при выходе из блока в обратном порядке. Аргументы читаются в момент выхода. `finally` выполняется после обработчика, даже при return. При повторной ошибке во время очистки сохраняется исходная.",
      "Блок `with` закриває файл на виході. Виклики `defer` виконуються на виході з блоку у зворотному порядку. Аргументи читаються в момент виходу. `finally` виконується після обробника, навіть за return. За повторної помилки під час очищення зберігається початкова."
     ]
    ],
    [
     "code",
     "recovery.cel",
     "// The caller chooses which failures to handle.\nimport std.fs as fs\nimport std.path as path\n\nfunc load(filename: str) -> Result[str, str]:\n    let text = fs.read(filename)?\n    return Ok(text)\n\nfunc first(filename: str) -> str:\n    let reader = fs.open(filename)\n    defer reader.close()\n    return reader.read_line()\n\nlet folder = fs.temp_dir()\nlet filename = path.join(folder, \"notes.txt\")\ntry:\n    print(load(filename).is_err())\n    with fs.open(filename, \"w\") as output:\n        output.write_line(\"First note\")\n    print(first(filename))\n    fs.remove(filename)\n    print(fs.read(filename))\nexcept FileNotFoundError:\n    print(\"No more notes\")\nexcept Error as e:\n    print(e.message)\nfinally:\n    fs.rmdir(folder)",
     "true\nFirst note\nNo more notes"
    ],
    [
     "p",
     [
      "Handle specific errors first. `IOError` includes `FileNotFoundError`. `Error` catches all ordinary exceptions. An unhandled Celer exception reports function names and declaration lines.",
      "Сначала обрабатывайте конкретные ошибки. `IOError` включает `FileNotFoundError`. `Error` ловит все обычные исключения. При необработанном исключении Celer выводит имена функций и строки объявлений.",
      "Спершу обробляйте конкретні помилки. `IOError` охоплює `FileNotFoundError`. `Error` ловить усі звичайні винятки. За необробленого винятку Celer виводить назви функцій і рядки оголошень."
     ]
    ],
    [
     "code",
     "main.cel",
     "try:\n    raise ValueError(\"Invalid score\")\nexcept Error as e:\n    print(e.kind, e.message)",
     "ValueError Invalid score"
    ]
   ]
  },
  "shortcuts": {
   "title": [
    "Short syntax & loops",
    "Короткая запись и циклы",
    "Короткий запис і цикли"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Declare a mutable variable with `health := 160`. It has the same static type as `var health = 160`. Update it with `=`. Use `let` for a binding that cannot be reassigned.",
      "Запись `health := 160` объявляет изменяемую переменную того же статического типа, что и `var health = 160`. Для изменения используйте `=`. Если новое значение присваивать не нужно, выбирайте `let`.",
      "Запис `health := 160` оголошує змінну того самого статичного типу, що й `var health = 160`. Для зміни використовуйте `=`. Якщо переприсвоєння не потрібне, обирайте `let`."
     ]
    ],
    [
     "h",
     [
      "Return and swap values",
      "Возврат и обмен значениями",
      "Повернення й обмін значеннями"
     ]
    ],
    [
     "p",
     [
      "`return a, b` returns a tuple. For `x, y = y, x` both values are evaluated before either variable changes. Use `_` to discard a position. Each name on the left of `:=` must be new in that scope.",
      "Запись `return a, b` возвращает кортеж. При `x, y = y, x` оба значения вычисляются до присваивания. Ненужное значение можно пропустить через `_`. Все имена слева от `:=` должны быть новыми в текущей области видимости.",
      "Запис `return a, b` повертає кортеж. У виразі `x, y = y, x` обидва значення обчислюються до присвоєння. Непотрібне значення можна пропустити через `_`. Усі імена ліворуч від `:=` мають бути новими в поточній області видимості."
     ]
    ],
    [
     "code",
     "pairs.cel",
     "// Return two values, then swap them without a temporary variable.\nfunc bounds(a: int, b: int):\n    return a if a < b else b, b if a < b else a\n\nlow, high := bounds(42, 7)\nprint(low, high)\nlow, high = high, low\nprint(low, high)",
     "7 42\n42 7"
    ],
    [
     "h",
     [
      "repeat · loop",
      "repeat · loop",
      "repeat · loop"
     ]
    ],
    [
     "p",
     [
      "`repeat n as i` evaluates the count once. The read-only index starts at zero. A nonpositive count skips the block. Omit `as i` when you do not need an index. Use `loop` with `break` when the number of iterations is unknown.",
      "Цикл `repeat n as i` вычисляет число повторений один раз. Индекс доступен только для чтения и начинается с нуля. При n ≤ 0 блок пропускается. Можно опустить `as i`. Если число повторений неизвестно, используйте `loop` с `break`.",
      "Цикл `repeat n as i` обчислює кількість повторень один раз. Індекс доступний лише для читання й починається з нуля. За n ≤ 0 блок пропускається. Можна опустити `as i`. Коли кількість повторень невідома, використовуйте `loop` з `break`."
     ]
    ],
    [
     "h",
     [
      "Percentages and conditions",
      "Проценты и условия",
      "Відсотки й умови"
     ]
    ],
    [
     "p",
     [
      "`25%` is a float literal equal to `0.25`. A following divisor means remainder, as in `7%2` and `7%-2`. Write `(25%) + (10%)` to avoid ambiguity with signed divisors. The expression `a if condition else b` evaluates only the chosen branch.",
      "Литерал `25%` имеет тип float и равен `0.25`. Если дальше идёт делитель, как в `7%2` или `7%-2`, вычисляется остаток. Пишите `(25%) + (10%)`, чтобы избежать неоднозначности со знаком делителя. В выражении `a if condition else b` вычисляется только выбранная ветвь.",
      "Літерал `25%` має тип float і дорівнює `0.25`. Якщо далі йде дільник, як у `7%2` або `7%-2`, обчислюється остача. Пишіть `(25%) + (10%)`, щоб уникнути неоднозначності зі знаком дільника. Вираз `a if condition else b` обчислює лише вибрану гілку."
     ]
    ],
    [
     "code",
     "rounds.cel",
     "// A percent literal is a float. Modulo still works between operands.\nhealth := 160\nrepeat 3 as round:\n    let damage = health * 25%\n    let phase = \"even\" if round % 2 == 0 else \"odd\"\n    print(\"Round {round + 1} ({phase}) • {damage:.1f} damage\")\n    health -= 20\n\nrepeat 2:\n    print(\"Ready!\")\n\nloop:\n    health += 10\n    if health >= 130:\n        break\nprint(health)",
     "Round 1 (even) • 40.0 damage\nRound 2 (odd) • 35.0 damage\nRound 3 (even) • 30.0 damage\nReady!\nReady!\n130"
    ]
   ]
  },
  "testing": {
   "title": [
    "Testing with assert",
    "Тесты и assert",
    "Тести й assert"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Open `testing.cel` in Studio. Run the file normally to see the score. Click ▶ beside a test to run that case or press ⇧⌘T to test the active file, including unsaved edits.",
      "Откройте `testing.cel` в Studio. Обычный запуск покажет счёт. Нажмите ▶ у теста для отдельного запуска или ⇧⌘T для проверки всего активного файла с несохранёнными изменениями.",
      "Відкрийте `testing.cel` у Studio. Звичайний запуск покаже рахунок. Натисніть ▶ біля тесту для окремого запуску або ⇧⌘T для перевірки всього активного файлу з незбереженими змінами."
     ]
    ],
    [
     "h",
     [
      "test · assert",
      "test · assert",
      "test · assert"
     ]
    ],
    [
     "p",
     [
      "Each top-level test needs a unique name within its file. An assertion requires a bool. Try changing 6 to 7 and click the E0501 diagnostic to locate the failure.",
      "Каждому тесту на верхнем уровне нужно уникальное в файле имя. Оператор assert принимает bool. Замените 6 на 7 и нажмите на ошибку E0501 для перехода к проверке.",
      "Кожному тесту на верхньому рівні потрібна унікальна в межах файлу назва. Оператор assert приймає bool. Замініть 6 на 7 і натисніть на помилку E0501 для переходу до перевірки."
     ]
    ],
    [
     "code",
     "testing.cel",
     "// Use the triangle beside a test, or run celer test testing.cel.\nfunc score(hits: int) -> int:\n    total := 0\n    repeat hits as i:\n        total += i + 1\n    return total\n\ntest \"No hits\":\n    assert score(0) == 0\n\ntest \"Three hits\":\n    assert score(3) == 6\n\nfunc main():\n    print(\"Score:\", score(3))",
     "Score: 6"
    ],
    [
     "h",
     [
      "Command line",
      "Командная строка",
      "Командний рядок"
     ]
    ],
    [
     "p",
     [
      "From the examples directory, run the file, the case declared on line 8 or all test files under this directory. Failures produce a nonzero exit code.",
      "Из каталога примеров можно запустить файл, один тест по строке объявления 8 или все тесты в каталоге и подкаталогах. При ошибке код завершения ненулевой.",
      "З каталогу прикладів можна запустити файл, один тест за рядком оголошення 8 або всі тести в каталозі й підкаталогах. У разі помилки код завершення ненульовий."
     ]
    ],
    [
     "code",
     "Terminal",
     "celer test testing.cel\nceler test testing.cel --line 8\nceler test",
     ""
    ],
    [
     "note",
     [
      "Test builds skip `func main()`. Top-level statements run once per case in a fresh process. Keep interactive code in main. Ordinary builds check test bodies and omit their code. Assertions outside tests remain active.",
      "При тестировании `func main()` пропускается. Команды верхнего уровня выполняются перед каждым тестом в отдельном процессе. Интерактивный код помещайте в main. Обычная сборка проверяет тесты и исключает их код. Проверки assert вне тестов остаются активными.",
      "Під час тестування `func main()` пропускається. Команди верхнього рівня виконуються перед кожним тестом в окремому процесі. Інтерактивний код розміщуйте в main. Звичайна збірка перевіряє тести й вилучає їхній код. Перевірки assert поза тестами залишаються активними."
     ]
    ]
   ]
  },
  "numbers": {
   "title": [
    "Arithmetic & logic",
    "Арифметика и логика",
    "Арифметика й логіка"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Use parentheses to make the order of operations explicit. Integer overflow is checked.",
      "Для явного порядка операций используйте скобки. Переполнение целых чисел проверяется.",
      "Для явного порядку операцій використовуйте дужки. Переповнення цілих чисел перевіряється."
     ]
    ],
    [
     "h",
     [
      "Division and powers",
      "Деление и степени",
      "Ділення і степені"
     ]
    ],
    [
     "p",
     [
      "`/` gives a floating result. `div` rounds down, so −7 divided by 2 gives −4 and the remainder is 1. Powers associate to the right.",
      "Оператор `/` даёт дробный результат. Оператор `div` округляет вниз, поэтому −7 делится на 2 с результатом −4 и остатком 1. Возведение в степень выполняется справа налево.",
      "Оператор `/` дає дробовий результат. Оператор `div` округлює вниз, тому −7 ділиться на 2 з результатом −4 і остачею 1. Піднесення до степеня виконується справа наліво."
     ]
    ],
    [
     "code",
     "main.cel",
     "print(-7 / 2, -7 div 2, -7 % 2)\nprint(2 ** 3 ** 2)",
     "-3.5 -4 1\n512"
    ],
    [
     "h",
     [
      "Conditions",
      "Условия",
      "Умови"
     ]
    ],
    [
     "p",
     [
      "Combine comparisons with `and`, `or` and `not`. Conditions require a Boolean. Write `count != 0` explicitly. A line comment starts with `//`.",
      "Соединяйте сравнения через `and`, `or` и `not`. В условии нужен логический тип. Пишите `count != 0` явно. Однострочный комментарий начинается с `//`.",
      "Поєднуйте порівняння через `and`, `or` і `not`. Умова потребує логічного типу. Пишіть `count != 0` явно. Однорядковий коментар починається з `//`."
     ]
    ],
    [
     "code",
     "main.cel",
     "let age = 24\nlet blocked = false\nprint(18 <= age < 65 and not blocked)",
     "true"
    ]
   ]
  },
  "control": {
   "title": [
    "Conditions & loops",
    "Условия и циклы",
    "Умови й цикли"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Indent each block by four spaces. A colon opens a block and a smaller indent closes it.",
      "Делайте отступ в четыре пробела. Двоеточие открывает блок, уменьшение отступа закрывает его.",
      "Робіть відступ у чотири пробіли. Двокрапка відкриває блок, зменшення відступу закриває його."
     ]
    ],
    [
     "h",
     [
      "if · elif · else",
      "if · elif · else",
      "if · elif · else"
     ]
    ],
    [
     "p",
     [
      "Only the first matching branch runs. Change the input to test each boundary.",
      "Выполняется первая подходящая ветка. Меняйте значение для проверки границ.",
      "Виконується перша відповідна гілка. Змінюйте значення для перевірки меж."
     ]
    ],
    [
     "code",
     "main.cel",
     "let speed = 64\nif speed > 80:\n    print(\"Fast\")\nelif speed > 0:\n    print(\"Moving\")\nelse:\n    print(\"Idle\")",
     "Moving"
    ],
    [
     "h",
     [
      "for · range",
      "for · range",
      "for · range"
     ]
    ],
    [
     "p",
     [
      "`0..5` excludes 5. `0..=5` includes it. A third argument to `range` sets the step. Skip an iteration with `continue` or exit the loop with `break`.",
      "Диапазон `0..5` исключает 5, `0..=5` включает. Третий аргумент `range` задаёт шаг. Оператор `continue` пропускает итерацию, `break` завершает цикл.",
      "Діапазон `0..5` виключає 5, `0..=5` включає. Третій аргумент `range` задає крок. Оператор `continue` пропускає ітерацію, `break` завершує цикл."
     ]
    ],
    [
     "code",
     "main.cel",
     "var total = 0\nfor i in 1..=10:\n    if i % 2 == 0:\n        continue\n    total += i\nprint(total)",
     "25"
    ],
    [
     "h",
     [
      "while",
      "while",
      "while"
     ]
    ],
    [
     "p",
     [
      "Change the loop condition inside the body so it can terminate.",
      "Меняйте значение внутри цикла, чтобы условие могло стать ложным.",
      "Змінюйте значення всередині циклу, щоб умова могла стати хибною."
     ]
    ],
    [
     "code",
     "main.cel",
     "var count = 3\nwhile count > 0:\n    print(count)\n    count--",
     "3\n2\n1"
    ]
   ]
  },
  "functions": {
   "title": [
    "Functions & scope",
    "Функции и область видимости",
    "Функції та область видимості"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Give parameters types. A one-line function can infer its return type from the expression after `=`.",
      "Укажите типы параметров. В однострочной функции компилятор может вывести тип результата из выражения после `=`.",
      "Укажіть типи параметрів. В однорядковій функції компілятор може вивести тип результату з виразу після `=`."
     ]
    ],
    [
     "h",
     [
      "Named arguments",
      "Именованные аргументы",
      "Іменовані аргументи"
     ]
    ],
    [
     "p",
     [
      "Set defaults in the declaration. Supply arguments by name to make the call easier to read.",
      "Задайте значения по умолчанию в объявлении. Имена аргументов делают смысл вызова понятнее.",
      "Задайте типові значення в оголошенні. Імена аргументів допоможуть зрозуміти виклик."
     ]
    ],
    [
     "code",
     "main.cel",
     "func square(x: int) = x * x\n\nfunc distance2(x: int, y: int = 0) -> int:\n    return square(x) + square(y)\n\nprint(distance2(6), distance2(y=4, x=3))",
     "36 25"
    ],
    [
     "h",
     [
      "Overloads and scope",
      "Перегрузки и область видимости",
      "Перевантаження й область видимості"
     ]
    ],
    [
     "p",
     [
      "Functions with different parameter types may share a name. The compiler prefers fewer conversions. Parameters and local variables stay inside their block.",
      "Функции с разными типами параметров могут иметь одно имя. Компилятор предпочитает меньше преобразований. Параметры и локальные переменные доступны в пределах своего блока.",
      "Функції з різними типами параметрів можуть мати одне ім’я. Компілятор віддає перевагу меншій кількості перетворень. Параметри та локальні змінні доступні в межах свого блоку."
     ]
    ],
    [
     "code",
     "main.cel",
     "func add(a: int, b: int) -> int = a + b\nfunc add(a: str, b: str) -> str = a + b\nprint(add(19, 23), add(\"Ce\", \"ler\"))",
     "42 Celer"
    ],
    [
     "h",
     [
      "Recursion and main",
      "Рекурсия и main",
      "Рекурсія та main"
     ]
    ],
    [
     "p",
     [
      "Declare a recursive return type explicitly. The base case stops the calls. Here Celer calls `main` automatically.",
      "Укажите возвращаемый тип рекурсивной функции явно. Базовый случай останавливает вызовы. Здесь Celer вызывает `main` автоматически.",
      "Явно вкажіть тип результату рекурсивної функції. Базовий випадок зупиняє виклики. Тут Celer викликає `main` автоматично."
     ]
    ],
    [
     "code",
     "main.cel",
     "func factorial(n: int) -> int:\n    if n <= 1:\n        return 1\n    return n * factorial(n - 1)\n\nfunc main():\n    print(factorial(6))",
     "720"
    ]
   ]
  },
  "strings": {
   "title": [
    "Strings & input",
    "Строки и ввод",
    "Рядки та введення"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Strings use UTF-8. Indices and `len` count Unicode scalar values. A displayed character can contain several of them.",
      "Строки хранятся в UTF-8. Индексы и `len` считают скалярные значения Unicode. В одном видимом символе их может быть несколько.",
      "Рядки зберігаються в UTF-8. Індекси та `len` рахують скалярні значення Unicode. Один видимий символ може містити кілька таких значень."
     ]
    ],
    [
     "h",
     [
      "Slices",
      "Срезы",
      "Зрізи"
     ]
    ],
    [
     "p",
     [
      "Index zero is the first character. A negative index counts from the end. In `[start:stop:step]` the stop position is excluded.",
      "Индекс ноль обозначает первый символ. Отрицательный индекс отсчитывается с конца. В `[start:stop:step]` конечная позиция исключается.",
      "Індекс нуль означає перший символ. Від’ємний індекс рахується з кінця. У `[start:stop:step]` кінцева позиція виключається."
     ]
    ],
    [
     "code",
     "main.cel",
     "let word = \"Київ 🚀\"\nprint(word[0:4], word[-1], len(word))\nprint(word[::-1])",
     "Київ 🚀 6\n🚀 вїиК"
    ],
    [
     "h",
     [
      "Interpolation",
      "Интерполяция",
      "Інтерполяція"
     ]
    ],
    [
     "p",
     [
      "Expressions go inside braces. Use `.2f` for two decimal places, `x` for hexadecimal and `b` for binary. Double a brace to print it.",
      "Внутри фигурных скобок пишут выражения. Формат `.2f` оставляет два знака после запятой, `x` задаёт шестнадцатеричное представление, `b` — двоичное. Чтобы напечатать скобку, удвойте её.",
      "У фігурних дужках пишуть вирази. Формат `.2f` залишає два знаки після коми, `x` задає шістнадцяткове подання, `b` — двійкове. Щоб надрукувати дужку, подвойте її."
     ]
    ],
    [
     "code",
     "main.cel",
     "let n = 42\nprint(\"{n:05}  {n:x}  {n:b}\")\nprint(\"{{total}} = {3 * 9.99:.2f}\")",
     "00042  2a  101010\n{total} = 29.97"
    ],
    [
     "h",
     [
      "input()",
      "input()",
      "input()"
     ]
    ],
    [
     "p",
     [
      "Enter a line and press Return. Convert text with `int` or `float`. An invalid number stops the current program with ValueError.",
      "Введите строку и нажмите Enter. Преобразуйте текст через `int` или `float`. Некорректное число останавливает программу с ошибкой ValueError.",
      "Введіть рядок і натисніть Enter. Перетворіть текст за допомогою `int` або `float`. Некоректне число зупиняє програму з помилкою ValueError."
     ]
    ],
    [
     "code",
     "input.cel",
     "let name = input(\"Name? \")\nlet n = int(input(\"Number? \"))\nprint(\"{name} × {n}\")",
     ""
    ]
   ]
  },
  "collections": {
   "title": [
    "Lists & arrays",
    "Списки и массивы",
    "Списки й масиви"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Choose `list[T]` when the length changes, or `array[T, N]` for a fixed number of items.",
      "Выбирайте `list[T]` для переменной длины, `array[T, N]` для фиксированного числа элементов.",
      "Вибирайте `list[T]` для змінної довжини, `array[T, N]` для фіксованої кількості елементів."
     ]
    ],
    [
     "h",
     [
      "Copy or share",
      "Копия или ссылка",
      "Копія чи посилання"
     ]
    ],
    [
     "p",
     [
      "Assignment shares a list. A slice creates a new outer list. Observe which values change after `append`.",
      "Присваивание сохраняет ссылку на список. Срез создаёт новый внешний список. Посмотрите, что изменится после `append`.",
      "Присвоєння зберігає посилання на список. Зріз створює новий зовнішній список. Зверніть увагу, що зміниться після `append`."
     ]
    ],
    [
     "code",
     "main.cel",
     "var scores = [12, 18, 21]\nvar alias = scores\nlet saved = scores[:]\nalias.append(30)\nprint(scores, saved)\nprint(alias is scores)",
     "[12, 18, 21, 30] [12, 18, 21]\ntrue"
    ],
    [
     "h",
     [
      "Comprehensions",
      "Генераторы списков",
      "Генератори списків"
     ]
    ],
    [
     "p",
     [
      "A comprehension builds the entire result immediately. Add an `if` filter after the source.",
      "Генератор сразу создаёт весь список. Для фильтрации добавьте `if` после источника.",
      "Генератор одразу створює весь список. Для фільтрації додайте `if` після джерела."
     ]
    ],
    [
     "code",
     "main.cel",
     "let squares = [i ** 2 for i in range(10) if i % 2 == 0]\nprint(squares)",
     "[0, 4, 16, 36, 64]"
    ],
    [
     "h",
     [
      "Mixed values",
      "Смешанные значения",
      "Змішані значення"
     ]
    ],
    [
     "p",
     [
      "Declare `any` explicitly to store different scalar types. For a known group of fields, use a [tuple](tables) or [structure](structs).",
      "Чтобы сохранить скалярные значения разных типов, явно укажите `any`. Для известного набора полей подойдёт [кортеж](tables) или [структура](structs).",
      "Щоб зберегти скалярні значення різних типів, явно вкажіть `any`. Для відомого набору полів підійде [кортеж](tables) або [структура](structs)."
     ]
    ],
    [
     "code",
     "main.cel",
     "let row: list[any] = [\"Ada\", 42, true]\nprint(row)",
     "[Ada, 42, true]"
    ],
    [
     "h",
     [
      "Fixed size",
      "Фиксированный размер",
      "Фіксований розмір"
     ]
    ],
    [
     "code",
     "main.cel",
     "var rgb: array[int, 3] = [32, 128, 255]\nrgb[0] = 64\nprint(rgb, len(rgb))",
     "[64, 128, 255] 3"
    ]
   ]
  },
  "tables": {
   "title": [
    "Dictionaries, sets & tuples",
    "Словари, множества и кортежи",
    "Словники, множини й кортежі"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Store a value by key, keep only distinct items, or return several values together.",
      "Храните значения по ключу, выбирайте уникальные элементы или возвращайте несколько значений вместе.",
      "Зберігайте значення за ключем, вибирайте унікальні елементи або повертайте кілька значень разом."
     ]
    ],
    [
     "h",
     [
      "dict",
      "dict",
      "dict"
     ]
    ],
    [
     "p",
     [
      "Check membership before reading a missing key. Iteration follows insertion order.",
      "Проверяйте наличие ключа до чтения. Обход идёт в порядке добавления.",
      "Перевіряйте наявність ключа перед читанням. Обхід відбувається в порядку додавання."
     ]
    ],
    [
     "code",
     "main.cel",
     "var counts: dict[str, int] = {}\nfor word in [\"sky\", \"sun\", \"sky\"]:\n    if word in counts:\n        counts[word] += 1\n    else:\n        counts[word] = 1\nfor key in counts:\n    print(\"{key} = {counts[key]}\")",
     "sky = 2\nsun = 1"
    ],
    [
     "h",
     [
      "set",
      "set",
      "set"
     ]
    ],
    [
     "p",
     [
      "Duplicate items appear only once. Use `in` to test membership.",
      "Повторяющиеся элементы хранятся один раз. Для проверки наличия используйте `in`.",
      "Повторювані елементи зберігаються один раз. Для перевірки наявності використовуйте `in`."
     ]
    ],
    [
     "code",
     "main.cel",
     "var tags = {\"code\", \"art\", \"code\"}\ntags.add(\"music\")\nprint(len(tags), \"art\" in tags)",
     "3 true"
    ],
    [
     "h",
     [
      "tuple",
      "tuple",
      "tuple"
     ]
    ],
    [
     "p",
     [
      "Unpack a fixed group of values into separate names.",
      "Распакуйте фиксированную группу значений в отдельные переменные.",
      "Розпакуйте фіксовану групу значень в окремі змінні."
     ]
    ],
    [
     "code",
     "main.cel",
     "func player() -> tuple[str, int]:\n    return (\"Ada\", 120)\n\nlet name, points = player()\nprint(name, points)",
     "Ada 120"
    ]
   ]
  },
  "structs": {
   "title": [
    "Structures & methods",
    "Структуры и методы",
    "Структури й методи"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "A structure groups typed fields. Its constructor accepts positional and named arguments.",
      "Структура объединяет типизированные поля. Конструктор принимает позиционные и именованные аргументы.",
      "Структура об’єднує типізовані поля. Конструктор приймає позиційні та іменовані аргументи."
     ]
    ],
    [
     "h",
     [
      "Value semantics",
      "Копирование значений",
      "Копіювання значень"
     ]
    ],
    [
     "p",
     [
      "Changing a field on a copy leaves the original field intact. A list field still shares its underlying storage.",
      "Изменение поля копии сохраняет исходное поле. Если поле содержит список, хранилище списка остаётся общим.",
      "Зміна поля копії зберігає початкове поле. Якщо поле містить список, сховище списку залишається спільним."
     ]
    ],
    [
     "code",
     "main.cel",
     "struct Player:\n    let name: str\n    var score: int = 0\n\n    mut func add(points: int):\n        self.score += points\n\nlet original = Player(\"Ada\")\nvar copy = original\ncopy.add(25)\nprint(original.score, copy.score)",
     "0 25"
    ],
    [
     "h",
     [
      "Operators",
      "Операторы",
      "Оператори"
     ]
    ],
    [
     "p",
     [
      "A method that writes to `self` needs `mut`. An operator can instead construct a fresh result from both operands.",
      "Для записи в `self` укажите `mut`. Оператор может создать новый результат из двух операндов.",
      "Для запису в `self` вкажіть `mut`. Оператор може створити новий результат із двох операндів."
     ]
    ],
    [
     "code",
     "vectors.cel",
     "// Define what adding two vectors means.\nstruct Vector2:\n    var x: float\n    var y: float\n\n    operator +(other: Vector2) -> Vector2:\n        return Vector2(self.x + other.x, self.y + other.y)\n\nlet start = Vector2(2, 3)\nlet offset = Vector2(5, -1)\nprint(start + offset)",
     "Vector2(x: 7.0, y: 2.0)"
    ]
   ]
  },
  "enums": {
   "title": [
    "Enums & match",
    "Перечисления и match",
    "Переліки й match"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "An enum describes a closed set of variants. A variant can carry its own data.",
      "Перечисление задаёт конечный набор вариантов. У каждого варианта могут быть свои данные.",
      "Перелік задає скінченний набір варіантів. Кожен варіант може мати власні дані."
     ]
    ],
    [
     "h",
     [
      "Match a value",
      "Разбор значения",
      "Розбір значення"
     ]
    ],
    [
     "p",
     [
      "List every variant or use `case _` as a final catch-all. The name `n` exists only inside its branch.",
      "Перечислите все варианты или завершите разбор веткой `case _`. Имя `n` существует только внутри своей ветки.",
      "Перелічіть усі варіанти або завершіть розбір гілкою `case _`. Ім’я `n` існує лише у своїй гілці."
     ]
    ],
    [
     "code",
     "main.cel",
     "enum Event:\n    Award(points: int)\n    Reset\n\nvar score = 0\nfor event in [Event.Award(10), Event.Reset, Event.Award(3)]:\n    match event:\n        case Event.Award(n):\n            score += n\n        case Event.Reset:\n            score = 0\nprint(score)",
     "3"
    ],
    [
     "h",
     [
      "Match an expression",
      "Выражение match",
      "Вираз match"
     ]
    ],
    [
     "code",
     "colors.cel",
     "// Every traffic light color has a matching branch.\nenum Color:\n    Red\n    Amber\n    Green\n\nfor color in [Color.Red, Color.Amber, Color.Green]:\n    let action = match color:\n        case Color.Red => \"Stop\"\n        case Color.Amber => \"Wait\"\n        case Color.Green => \"Go\"\n    print(\"{color} → {action}\")",
     "Color.Red → Stop\nColor.Amber → Wait\nColor.Green → Go"
    ]
   ]
  },
  "modules": {
   "title": [
    "Modules & imports",
    "Модули и импорты",
    "Модулі й імпорт"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "A `.cel` file is a module. Split the program when two files have different reasons to change.",
      "Файл `.cel` — это модуль. Вынесите вычисления из файла, который отвечает за вывод.",
      "Файл `.cel` — це модуль. Винесіть обчислення з файлу, що відповідає за виведення."
     ]
    ],
    [
     "h",
     [
      "Two files",
      "Два файла",
      "Два файли"
     ]
    ],
    [
     "p",
     [
      "Save both files in `src/`. Run `main.cel`. The leading dot searches the current directory. The result is 5.",
      "Сохраните оба файла в `src/`. Запустите `main.cel`. Точка в начале имени задаёт поиск в текущем каталоге. Результат равен 5.",
      "Збережіть обидва файли у `src/`. Запустіть `main.cel`. Крапка на початку імені задає пошук у поточному каталозі. Результат дорівнює 5."
     ]
    ],
    [
     "code",
     "geometry.cel",
     "from std.math import sqrt\n\nstruct Point:\n    var x: float\n    var y: float\n\nfunc distance(p: Point) -> float:\n    return sqrt(p.x * p.x + p.y * p.y)",
     ""
    ],
    [
     "code",
     "main.cel",
     "from .geometry import Point, distance\nprint(distance(Point(3, 4)))",
     "5.0"
    ],
    [
     "h",
     [
      "Visibility",
      "Видимость",
      "Видимість"
     ]
    ],
    [
     "p",
     [
      "Declarations are public by default. Use `private` or `internal` for file-local helpers. Explicit imports take priority over `*`. Resolve ambiguous names with `as`.",
      "Объявления по умолчанию публичны. Для локальных функций файла есть `private` и `internal`. Явный импорт приоритетнее `*`. При совпадении имён используйте `as`.",
      "Оголошення типово публічні. Для локальних функцій файлу є `private` та `internal`. Явний імпорт має пріоритет над `*`. У разі збігу імен використовуйте `as`."
     ]
    ],
    [
     "extra",
     "Route"
    ]
   ]
  },
  "builtins": {
   "title": [
    "Built-in functions",
    "Встроенные функции",
    "Вбудовані функції"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "These functions are available without imports. In Studio, place the caret on a name and press F1 to jump to its reference.",
      "Эти функции доступны без импорта. В Studio поставьте каретку на имя и нажмите F1 для перехода к справке.",
      "Ці функції доступні без імпорту. У Studio поставте курсор на ім’я й натисніть F1 для переходу до довідки."
     ]
    ],
    [
     "h",
     [
      "print",
      "print",
      "print"
     ]
    ],
    [
     "p",
     [
      "Print one or more values separated by spaces, followed by a newline. Use [interpolation](strings) to control formatting.",
      "Выводит значения через пробел и переводит строку. Для настройки формата используйте [интерполяцию](strings).",
      "Виводить значення через пробіл і переходить на новий рядок. Щоб змінити формат, використовуйте [інтерполяцію](strings)."
     ]
    ],
    [
     "code",
     "main.cel",
     "let points = 42\nprint(\"Score\", points)\nprint(\"Score = {points:05}\")",
     "Score 42\nScore = 00042"
    ],
    [
     "h",
     [
      "input",
      "input",
      "input"
     ]
    ],
    [
     "p",
     [
      "Read one line from the console. The result is a string. Press Enter to submit it.",
      "Читает одну строку из консоли и возвращает текст. Для отправки нажмите Enter.",
      "Читає один рядок із консолі й повертає текст. Щоб надіслати рядок, натисніть Enter."
     ]
    ],
    [
     "code",
     "input.cel",
     "let name = input(\"Name? \")\nprint(\"Hello, {name}!\")",
     ""
    ],
    [
     "h",
     [
      "len",
      "len",
      "len"
     ]
    ],
    [
     "p",
     [
      "Count elements in a collection or Unicode scalar values in a string. The result has type `int`.",
      "Возвращает количество элементов коллекции или скалярных значений Unicode в строке. Тип результата — `int`.",
      "Повертає кількість елементів колекції або скалярних значень Unicode в рядку. Тип результату — `int`."
     ]
    ],
    [
     "code",
     "main.cel",
     "let scores = [5, 8, 13]\nprint(len(scores), len(\"Київ\"))",
     "3 4"
    ],
    [
     "h",
     [
      "range",
      "range",
      "range"
     ]
    ],
    [
     "p",
     [
      "Iterate from zero or specify the start, exclusive end and nonzero step. See [loops](control).",
      "Начните с нуля или задайте начало, исключённую верхнюю границу и ненулевой шаг. См. [циклы](control).",
      "Почніть з нуля або задайте початок, виключену верхню межу й ненульовий крок. Див. [цикли](control)."
     ]
    ],
    [
     "code",
     "main.cel",
     "for i in range(2, 9, 3):\n    print(i)",
     "2\n5\n8"
    ],
    [
     "h",
     [
      "int · float · str",
      "int · float · str",
      "int · float · str"
     ]
    ],
    [
     "p",
     [
      "Convert numbers or parse numeric text. Invalid numeric input stops the program. Use `str` to convert a value to text.",
      "Преобразуют числа или разбирают числовой текст. Некорректная запись числа останавливает программу. Вызов `str` преобразует значение в текст.",
      "Перетворюють числа або розбирають числовий текст. Некоректний запис числа зупиняє програму. Виклик `str` перетворює значення на текст."
     ]
    ],
    [
     "code",
     "main.cel",
     "let number = int(\"21\")\nprint(float(number) / 2, str(number))",
     "10.5 21"
    ],
    [
     "h",
     [
      "append · reserve",
      "append · reserve",
      "append · reserve"
     ]
    ],
    [
     "p",
     [
      "Add one item to a list. Use `reserve` to request capacity in advance without changing its length.",
      "Метод `append` добавляет элемент в конец списка. Метод `reserve` заранее резервирует память, сохраняя длину.",
      "Метод `append` додає елемент у кінець списку. Метод `reserve` заздалегідь резервує пам’ять, зберігаючи довжину."
     ]
    ],
    [
     "code",
     "main.cel",
     "var scores: list[int] = []\nscores.reserve(100)\nscores.append(42)\nprint(scores)",
     "[42]"
    ],
    [
     "h",
     [
      "add · remove · clear",
      "add · remove · clear",
      "add · remove · clear"
     ]
    ],
    [
     "p",
     [
      "Use `add` on a set. The `remove` method deletes the first matching list entry, a set member or a dictionary key. Use `clear` to empty a collection.",
      "Метод `add` добавляет элемент в множество. Метод `remove` удаляет первое совпадение в списке, элемент множества или ключ словаря. Метод `clear` очищает коллекцию.",
      "Метод `add` додає елемент до множини. Метод `remove` видаляє перший збіг у списку, елемент множини або ключ словника. Метод `clear` очищує колекцію."
     ]
    ],
    [
     "code",
     "main.cel",
     "var tags = {\"sky\", \"sea\"}\ntags.add(\"sun\")\ntags.remove(\"sea\")\nprint(tags)\ntags.clear()\nprint(len(tags))",
     "{sky, sun}\n0"
    ]
   ]
  },
  "native-math": {
   "title": [
    "Native math",
    "Нативная математика",
    "Нативна математика"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Vectors store their components inline. Use vec2, vec3 or vec4 for floating point and ivec2, ivec3 or ivec4 for signed integers. The old std.vector module still works with lists.",
      "Векторы хранят компоненты внутри значения. Для дробных координат используйте vec2, vec3, vec4, для целых — ivec2, ivec3, ivec4. Прежний модуль std.vector продолжает работать со списками.",
      "Вектори зберігають компоненти всередині значення. Для дробових координат використовуйте vec2, vec3, vec4, для цілих — ivec2, ivec3, ivec4. Попередній модуль std.vector далі працює зі списками."
     ]
    ],
    [
     "code",
     "native_vectors.cel",
     "// One steering step with a speed limit.\nlet start = vec2(4, 6)\nlet goal = vec2(7, 10)\nlet velocity = start.direction_to(goal) * 2\nprint(start + velocity, start.distance_to(goal))\nlet normal = vec3.RIGHT.cross(vec3.UP)\nprint(normal, normal.xz, normal.zyx)",
     "vec2(5.2, 7.6) 5.0\nvec3(0.0, 0.0, 1.0) vec2(0.0, 1.0) vec3(1.0, 0.0, 0.0)"
    ],
    [
     "p",
     [
      "Read any combination of up to four components, such as v.yx or v.xxx. Assign a single component of a mutable variable. Normalizing zero returns zero. UP means negative Y in 2D and positive Y in 3D. FORWARD is negative Z.",
      "Читайте до четырёх компонентов в любом порядке, например v.yx и v.xxx. У изменяемой переменной можно записать одну компоненту. Нормализация нуля даёт ноль. UP указывает вдоль отрицательной Y в 2D и положительной Y в 3D. FORWARD направлен вдоль отрицательной Z.",
      "Читайте до чотирьох компонентів у довільному порядку, наприклад v.yx і v.xxx. У змінної можна записати один компонент. Нормалізація нуля дає нуль. UP вказує на від’ємну Y у 2D та додатну Y у 3D. FORWARD спрямований уздовж від’ємної Z."
     ]
    ],
    [
     "code",
     "Methods",
     "v.length()   v.length_squared()   v.dot(other)   v.distance_to(other)\nv.direction_to(target)   v.normalized()   v.limit_length(maximum)\nv.lerp(target, t)   v.move_towards(target, step)   v.reflect(unit_normal)\nv.angle_to(other)   v.clamp(low, high)   v.rotated(angle)\nv3.rotated(axis, angle)   v3.cross(other)",
     ""
    ],
    [
     "h",
     [
      "Matrices and rotations",
      "Матрицы и повороты",
      "Матриці й обертання"
     ]
    ],
    [
     "p",
     [
      "Use column vectors. Apply the rightmost matrix first. Unmarked angles are radians. Inverting a singular matrix raises a runtime error. Transform2D and Transform3D use homogeneous coordinates.",
      "Используйте векторы-столбцы. Первой действует крайняя правая матрица. Углы без единиц задаются в радианах. Для вырожденной матрицы inverse вызывает ошибку выполнения. Transform2D и Transform3D используют однородные координаты.",
      "Використовуйте вектори-стовпці. Першою діє крайня права матриця. Кути без одиниць задаються в радіанах. Для виродженої матриці inverse викликає помилку виконання. Transform2D і Transform3D використовують однорідні координати."
     ]
    ],
    [
     "code",
     "matrices.cel",
     "// Column vectors apply the rightmost transform first.\nlet world = mat4.translate(vec3(2, 1, 4)) * mat4.rotate_y(90deg)\nlet local = vec3(1, 0, 0)\nlet point = world.transform(local)\nprint(point, world.inverse().transform(point))\nprint(world.determinant())",
     "vec3(2.0, 1.0, 3.0) vec3(1.0, 0.0, -4.440892098500626e-16)\n1.0"
    ],
    [
     "code",
     "API",
     "mat2.identity()   mat3.rotate(angle)   mat3.translate(offset)\nmat4.rotate_x(angle)   mat4.rotate_y(angle)   mat4.rotate_z(angle)\nmat4.perspective(fov, aspect, near, far)\nmat4.orthographic(left, right, bottom, top, near, far)\nmat4.look_at(eye, target, up)   mat4.scale(size)\nm.transposed()   m.inverse()   m.determinant()   m.transform(point)\nquat.euler(x, y, z)   quat.look_at(direction)   q.slerp(other, t)   q.rotate(v)",
     ""
    ],
    [
     "code",
     "cube3d.cel",
     "// Spherical interpolation steers a satellite around a central cube.\nimport canvas as c\nc.window(\"Quaternion orbit\", 800, 520)\nlet start = quat.euler(0deg, 0deg, 0deg)\nlet end = quat.euler(45deg, 170deg, 0deg)\nwhile c.frame():\n    let t = ping_pong(c.time() * 0.4, 1)\n    let q = start.slerp(end, t)\n    c.clear()\n    c.camera(vec3(0, 3, 7), vec3.ZERO)\n    c.cube(vec3.ZERO, 1.4, 0x9066FF, t, t * 2)\n    c.cube(q.rotate(vec3(2, 0, 0)), 0.5, 0x67EBDD)\nc.close()",
     ""
    ],
    [
     "h",
     [
      "Color",
      "Цвет",
      "Колір"
     ]
    ],
    [
     "p",
     [
      "Use #RRGGBB or #RRGGBBAA. The rgb and rgba constructors accept byte RGB channels. Alpha and the stored r, g, b, a fields use 0 to 1. Hue is in degrees. Saturation, lightness and value use 0 to 1.",
      "Форматы цвета — #RRGGBB и #RRGGBBAA. В rgb и rgba задавайте RGB в байтах. Альфа и поля r, g, b, a лежат в диапазоне от 0 до 1. Тон задаётся в градусах, насыщенность, светлота и яркость — от 0 до 1.",
      "Формати кольору — #RRGGBB і #RRGGBBAA. У rgb та rgba задавайте RGB у байтах. Альфа й поля r, g, b, a мають діапазон від 0 до 1. Тон задається в градусах, насиченість, світлота та яскравість — від 0 до 1."
     ]
    ],
    [
     "code",
     "palette.cel",
     "// Edit a hex literal in Studio by clicking its underline.\nvar accent = color(\"#8B5CF6\")\naccent.a = 0.75\nprint(accent, accent.lighter(0.25), accent.inverted())\nprint(hsv(180, 1, 1).mix(rgb(255, 255, 255), 0.5))",
     "#8B5CF6BF #A885F8BF #74A309BF\n#80FFFF"
    ],
    [
     "h",
     [
      "Geometry and Canvas",
      "Геометрия и Canvas",
      "Геометрія та Canvas"
     ]
    ],
    [
     "p",
     [
      "Use import canvas as c to keep geometry names separate from drawing commands. A shape call on its own draws one frame. Assigning a circle creates a persistent object with a 2D position. Read the pointer with c.mouse_position().",
      "Импортируйте canvas как c для разделения имён фигур и команд рисования. Отдельный вызов рисует фигуру на один кадр. Присваивание результата circle создаёт постоянный объект с двумерной позицией. Координаты мыши даёт c.mouse_position().",
      "Імпортуйте canvas як c, щоб розділити імена фігур і команд малювання. Окремий виклик малює фігуру на один кадр. Присвоєння результату circle створює постійний об’єкт із двовимірною позицією. Координати миші дає c.mouse_position()."
     ]
    ],
    [
     "code",
     "API",
     "Rect(x,y,width,height)   Circle(center,radius)\nAABB(low,high)   Sphere(center,radius)\nshape.contains(point)   shape.intersects(same_kind)\nRay(origin,direction).at(t)   Plane(normal,offset).distance_to(point)\nclamp(x,lo,hi)   lerp(a,b,t)   inverse_lerp(a,b,x)   remap(x,a,b,c,d)\nsmoothstep(a,b,x)   smooth_damp(a,b,time,dt)   move_towards(a,b,step)\nwrap(x,a,b)   ping_pong(x,length)   approximately(a,b,epsilon)\nPI   TAU   E   INF   NAN",
     ""
    ],
    [
     "code",
     "bouncing_balls.cel",
     "// Reflect both balls at the walls and exchange normal velocities on contact.\nimport canvas as c\nc.window(\"Collision\", 760, 440)\nvar a = vec2(100, 200)\nvar b = vec2(640, 240)\nvar va = vec2(180, 10)\nvar vb = vec2(-140, -8)\nwhile c.frame():\n    let dt = clamp(c.delta(), 0, 0.03)\n    a += va * dt\n    b += vb * dt\n    if a.x < 26 or a.x > 734:\n        va.x = -va.x\n    if b.x < 26 or b.x > 734:\n        vb.x = -vb.x\n    if a.y < 26 or a.y > 414:\n        va.y = -va.y\n    if b.y < 26 or b.y > 414:\n        vb.y = -vb.y\n    let n = a.direction_to(b)\n    let closing = (va - vb).dot(n)\n    if Circle(a, 26).intersects(Circle(b, 26)) and closing > 0:\n        va -= n * closing\n        vb += n * closing\n    c.clear()\n    c.circle(a, 26, 0x55DDFF)\n    c.circle(b, 26, 0xFF8866)\nc.close()",
     ""
    ],
    [
     "code",
     "particles.cel",
     "// Deterministic sparks. Reuse the same position and velocity buffers.\nimport canvas as c\nc.window(\"Sparks\", 800, 500)\nvar points: list[vec2] = []\nvar speeds: list[vec2] = []\nlet origin = vec2(400, 250)\nfor i in range(600):\n    points.append(origin)\n    speeds.append(vec2(35 + i % 140, 0).rotated(float(i) * 2.4))\nlet ink = color(\"#6DEBDD\")\nwhile c.frame(0):\n    c.clear(0x101425)\n    let dt = c.delta()\n    for i in range(len(points)):\n        let p = points[i] + speeds[i] * dt\n        points[i] = origin if p.distance_to(origin) > 235 else p\n        c.circle(points[i], 2, ink)\nc.close()",
     ""
    ],
    [
     "code",
     "solar_system.cel",
     "// Circular orbits and a moon relative to its planet.\nimport canvas as c\nc.window(\"Orbits\", 800, 560)\nlet sun = vec2(400, 280)\nwhile c.frame():\n    let t = c.time()\n    let planet = sun + vec2(180, 0).rotated(t * 0.6)\n    let moon = planet + vec2(38, 0).rotated(t * 3)\n    c.clear(0x101321)\n    c.circle(sun, 42, 0xFFBB55)\n    c.circle(planet, 17, 0x44CCEE)\n    c.circle(moon, 6, 0xDDDDFF)\nc.close()",
     ""
    ]
   ]
  },
  "units": {
   "title": [
    "Units and constrained numbers",
    "Единицы и ограниченные числа",
    "Одиниці та обмежені числа"
   ],
   "group": 1,
   "blocks": [
    [
     "p",
     [
      "Write the unit next to the number. Addition converts the right operand to the unit on the left. The compiler rejects incompatible dimensions. Use .value to explicitly extract a float and .to(unit) to convert to a named unit.",
      "Пишите единицу слитно с числом. При сложении правое значение приводится к единице слева. Компилятор отклоняет несовместимые размерности. Поле .value извлекает число float, метод .to(единица) выполняет перевод.",
      "Пишіть одиницю разом із числом. Під час додавання праве значення переводиться в одиницю зліва. Компілятор відхиляє несумісні розмірності. Поле .value повертає число float, метод .to(одиниця) виконує перетворення."
     ]
    ],
    [
     "code",
     "units.cel",
     "// Unit names survive arithmetic. Values convert when dimensions match.\nlet speed = 100km / 2h\nlet length = 10m + 5cm\nprint(speed, length.to(cm))\nprint((2GiB).to(MiB), (90deg).to(rad))",
     "50 km/h 1005 cm\n2048 MiB 1.5707963267949 rad"
    ],
    [
     "code",
     "Units",
     "mm cm m km     ns us ms s min h     mg g kg t\ndeg rad        B KB MB GB KiB MiB GiB\nHz kHz MHz GHz     px",
     ""
    ],
    [
     "code",
     "simulation.cel",
     "// Constant acceleration integrated at 120 Hz.\nlet acceleration = 9.81m / 1s / 1s\nlet step = 1s / 120\nvar height = 50m\nvar velocity = 0m / 1s\nrepeat 120:\n    velocity += acceleration * step\n    height -= velocity * step\nprint(height, velocity)",
     "45.054125 m 9.81000000000001 m/s"
    ],
    [
     "h",
     [
      "Custom units and bounds",
      "Свои единицы и границы",
      "Власні одиниці та межі"
     ]
    ],
    [
     "p",
     [
      "Declare units at the top level. Use a positive scale for related units. Bounds include both endpoints. Out-of-range literals fail at compile time. Dynamic values are checked when assigned.",
      "Объявляйте единицы на верхнем уровне. Для связанных единиц задайте положительный масштаб. Обе границы включены. Литералы проверяются при компиляции, динамические значения — при присваивании.",
      "Оголошуйте одиниці на верхньому рівні. Для пов’язаних одиниць задайте додатний масштаб. Обидві межі включені. Літерали перевіряються під час компіляції, динамічні значення — під час присвоєння."
     ]
    ],
    [
     "code",
     "health.cel",
     "// Different resources cannot be spent in place of one another.\nunit hp\nunit gold\nunit gem = 100gold\ntype Percentage = int[0..=100]\nvar health = 100hp\nvar volume: Percentage = 75\nhealth -= 15hp\nlet purse = 2gem + 50gold\nprint(health, purse.to(gold), volume)",
     "85 hp 250 gold 75"
    ],
    [
     "note",
     [
      "Quantities use floating point. For exact accounting use integers in the smallest unit.",
      "Величины используют числа с плавающей точкой. Для точного учёта используйте целые числа в минимальных единицах.",
      "Величини використовують числа з рухомою комою. Для точного обліку використовуйте цілі числа в найменших одиницях."
     ]
    ]
   ]
  },
  "math": {
   "title": [
    "std.math",
    "std.math",
    "std.math"
   ],
   "group": 2,
   "blocks": [
    [
     "p",
     [
      "Import a module under a short name or import one function directly. Angles use radians.",
      "Импортируйте модуль под коротким именем или отдельную функцию. Углы задаются в радианах.",
      "Імпортуйте модуль під коротким іменем або окрему функцію. Кути задаються в радіанах."
     ]
    ],
    [
     "h",
     [
      "Circle area",
      "Площадь круга",
      "Площа круга"
     ]
    ],
    [
     "code",
     "main.cel",
     "import std.math as m\nfrom std.math import sqrt as root\n\nlet radius = root(25.0)\nlet area = m.PI * radius * radius\nprint(\"{area:.2f}\")",
     "78.54"
    ],
    [
     "h",
     [
      "Functions",
      "Функции",
      "Функції"
     ]
    ],
    [
     "p",
     [
      "`PI` and `E` are constants. Each function takes one `float` and returns a `float`, including rounding functions.",
      "Константы модуля — `PI` и `E`. Функции принимают один `float` и возвращают `float`, включая функции округления.",
      "Константи модуля — `PI` та `E`. Функції приймають один `float` і повертають `float`, зокрема функції округлення."
     ]
    ],
    [
     "api",
     "math"
    ]
   ]
  },
  "fs": {
   "title": [
    "std.fs",
    "std.fs",
    "std.fs"
   ],
   "group": 2,
   "blocks": [
    [
     "p",
     [
      "Read a whole file, process a stream or work with binary data. The example creates a private temporary directory and cleans up only its own files.",
      "Читайте файлы целиком, по частям или как байты. Пример создаёт временный каталог и удаляет только свои файлы.",
      "Читайте файли повністю, частинами або як байти. Приклад створює тимчасовий каталог і видаляє лише власні файли."
     ]
    ],
    [
     "h",
     [
      "Write and read",
      "Запись и чтение",
      "Запис і читання"
     ]
    ],
    [
     "code",
     "main.cel",
     "import std.fs as fs\nimport std.path as path\n\nlet dir = fs.temp_dir()\nlet file = path.join(dir, \"notes.txt\")\nfs.write(file, \"one\\ntwo\\n\")\nlet stream = fs.open(file, \"r\")\nwhile stream.has_next():\n    print(stream.read_line())\nstream.close()\nfs.remove(file)\nfs.rmdir(dir)",
     "one\ntwo"
    ],
    [
     "note",
     [
      "`write` replaces existing content. `append` adds text without inserting a newline. Check paths carefully before writing.",
      "Вызов `write` заменяет содержимое. Вызов `append` дописывает текст без переноса строки. Проверяйте пути до записи.",
      "Виклик `write` замінює вміст. Виклик `append` дописує текст без перенесення рядка. Перевіряйте шляхи перед записом."
     ]
    ],
    [
     "h",
     [
      "Streams",
      "Потоки",
      "Потоки"
     ]
    ],
    [
     "p",
     [
      "Choose `r`, `w` or `a` for reading, replacing or appending. Use `rb`, `wb` or `ab` for bytes. Stream large files in chunks. Text values are limited to 4,000,000 bytes.",
      "Режимы `r`, `w`, `a` открывают файл для чтения, перезаписи и дополнения. Для байтов есть `rb`, `wb`, `ab`. Большие файлы читайте частями. Лимит строки — 4 000 000 байт.",
      "Режими `r`, `w`, `a` відкривають файл для читання, перезапису й доповнення. Для байтів є `rb`, `wb`, `ab`. Великі файли читайте частинами. Ліміт рядка — 4 000 000 байтів."
     ]
    ],
    [
     "p",
     [
      "A file cursor counts bytes. Call `flush()` to send pending writes to the OS. Use `close()` once you finish with the stream.",
      "Позиция в файле измеряется в байтах. Вызовите `flush()`, чтобы передать буфер операционной системе. По окончании работы вызовите `close()`.",
      "Позиція у файлі вимірюється в байтах. Викличте `flush()`, щоб передати буфер операційній системі. Після завершення роботи викличте `close()`."
     ]
    ],
    [
     "api",
     "fs",
     "File."
    ],
    [
     "h",
     [
      "Binary data",
      "Двоичные данные",
      "Двійкові дані"
     ]
    ],
    [
     "code",
     "binary.cel",
     "// Unlike text, binary files can contain zero and invalid UTF-8 bytes.\nimport std.fs as fs\nimport std.path as path\n\nlet folder = fs.temp_dir()\nlet file = path.join(folder, \"pixels.bin\")\nlet pixels: list[u8] = [0, 64, 128, 255]\nfs.write_bytes(file, pixels)\nfs.append_bytes(file, [10, 20])\n\nlet reader = fs.open(file, \"rb\")\nwhile reader.has_next():\n    let chunk = reader.read_bytes(2)\n    print(chunk)\nreader.close()\nprint(\"All bytes:\", fs.read_bytes(file))\n\nfs.remove(file)\nfs.rmdir(folder)",
     "[0, 64]\n[128, 255]\n[10, 20]\nAll bytes: [0, 64, 128, 255, 10, 20]"
    ],
    [
     "h",
     [
      "File system",
      "Файловая система",
      "Файлова система"
     ]
    ],
    [
     "p",
     [
      "`mkdir` creates missing parents. `list_dir` returns sorted names. `rmdir` removes an empty directory. `modified` returns Unix seconds.",
      "Функция `mkdir` создаёт и родительские каталоги. `list_dir` сортирует имена. `rmdir` удаляет пустую папку. `modified` возвращает время Unix в секундах.",
      "Функція `mkdir` створює і батьківські каталоги. `list_dir` сортує імена. `rmdir` видаляє порожню папку. `modified` повертає час Unix у секундах."
     ]
    ],
    [
     "api",
     "fs",
     "!File."
    ]
   ]
  },
  "path": {
   "title": [
    "std.path",
    "std.path",
    "std.path"
   ],
   "group": 2,
   "blocks": [
    [
     "p",
     [
      "Use `join` to build paths with the platform’s directory separator.",
      "Собирайте пути через `join`, чтобы использовать разделитель текущей платформы.",
      "Складайте шляхи через `join`, щоб використовувати роздільник поточної платформи."
     ]
    ],
    [
     "h",
     [
      "Locate assets",
      "Поиск ресурсов",
      "Пошук ресурсів"
     ]
    ],
    [
     "p",
     [
      "Studio and `celer run` resolve relative paths from the entry file’s folder. A direct local build starts from the working directory unless `CELER_ASSETS` overrides it.",
      "Studio и `celer run` считают относительные пути от папки входного файла. При прямом запуске локальной сборки базой служит рабочий каталог, если не задана переменная `CELER_ASSETS`.",
      "Studio й `celer run` рахують відносні шляхи від папки вхідного файлу. Під час прямого запуску локальної збірки базою є робочий каталог, якщо не задано `CELER_ASSETS`."
     ]
    ],
    [
     "code",
     "main.cel",
     "import std.path as path\nlet file = path.join(\"assets\", \"levels\", \"start.json\")\nprint(path.parent(file), path.name(file))\nprint(path.stem(file), path.extension(file))",
     "assets/levels start.json\nstart .json"
    ],
    [
     "h",
     [
      "API",
      "API",
      "API"
     ]
    ],
    [
     "api",
     "path"
    ]
   ]
  },
  "json": {
   "title": [
    "std.json",
    "std.json",
    "std.json"
   ],
   "group": 2,
   "blocks": [
    [
     "p",
     [
      "Use typed accessors to read a JSON document. Check `has` before looking up an optional key and `kind` before converting an unfamiliar value.",
      "Для чтения JSON выбирайте метод нужного типа. Перед чтением необязательного ключа вызовите `has`, для проверки типа — `kind`.",
      "Для читання JSON вибирайте метод потрібного типу. Перед читанням необов’язкового ключа викличте `has`, для перевірки типу — `kind`."
     ]
    ],
    [
     "h",
     [
      "Build a document",
      "Создание документа",
      "Створення документа"
     ]
    ],
    [
     "code",
     "main.cel",
     "import std.json as json\nlet profile = json.object()\nlet scores = json.array()\nscores.push(42)\nprofile.set(\"scores\", scores)\nprint(json.stringify(profile))\nprint(profile.get(\"scores\").at(0).as_int())",
     "{\"scores\":[42]}\n42"
    ],
    [
     "h",
     [
      "Snapshots",
      "Снимки данных",
      "Знімки даних"
     ]
    ],
    [
     "p",
     [
      "`get` and `at` give independent snapshots. After editing a child, put it back with `set`. A missing key or incompatible type stops execution.",
      "Методы `get` и `at` возвращают независимые снимки. Изменённый дочерний объект запишите обратно через `set`. Отсутствующий ключ или неверный тип останавливают выполнение.",
      "Методи `get` та `at` повертають незалежні знімки. Змінений дочірній об’єкт запишіть назад через `set`. Відсутній ключ чи несумісний тип зупиняють виконання."
     ]
    ],
    [
     "api",
     "json"
    ]
   ]
  },
  "toml": {
   "title": [
    "std.toml",
    "std.toml",
    "std.toml"
   ],
   "group": 2,
   "blocks": [
    [
     "p",
     [
      "TOML works well for human-edited settings. Read a section, change it and store it back in the root table.",
      "TOML удобен для настроек, которые редактируют вручную. Прочитайте секцию, измените её и верните в корневую таблицу.",
      "TOML зручний для налаштувань, які редагують вручну. Прочитайте секцію, змініть її й поверніть до кореневої таблиці."
     ]
    ],
    [
     "h",
     [
      "Display settings",
      "Настройки экрана",
      "Налаштування екрана"
     ]
    ],
    [
     "code",
     "config.cel",
     "// Read a TOML section, edit its copy and store it back.\nimport std.toml as toml\n\nlet config = toml.parse(\"[display]\\nwidth = 1280\\nheight = 720\\n\")\nlet display = config.get(\"display\")\nprint(\"Width:\", display.get(\"width\").as_int())\ndisplay.set(\"fullscreen\", false)\nconfig.set(\"display\", display)\nprint(toml.stringify(config))",
     "Width: 1280\n[display]\nfullscreen = false\nheight = 720\nwidth = 1280"
    ],
    [
     "h",
     [
      "API",
      "API",
      "API"
     ]
    ],
    [
     "p",
     [
      "`toml.write` expects a table at the root. Use `stringify` to inspect the result before writing.",
      "Для `toml.write` нужна таблица в корне. Проверить результат до записи можно через `stringify`.",
      "Для `toml.write` потрібна таблиця в корені. Перевірити результат перед записом можна через `stringify`."
     ]
    ],
    [
     "api",
     "toml"
    ]
   ]
  },
  "csv": {
   "title": [
    "std.csv",
    "std.csv",
    "std.csv"
   ],
   "group": 2,
   "blocks": [
    [
     "p",
     [
      "A CSV document is a list of rows. Each cell starts as a string, including cells containing digits.",
      "CSV представляется списком строк таблицы. Все ячейки содержат текст, даже если в них записаны цифры.",
      "CSV подається списком рядків таблиці. Усі клітинки містять текст, навіть якщо в них записані цифри."
     ]
    ],
    [
     "h",
     [
      "Custom delimiter",
      "Свой разделитель",
      "Власний роздільник"
     ]
    ],
    [
     "code",
     "main.cel",
     "import std.csv as csv\nlet rows = csv.parse(\"name;score\\nAda;42\\n\", \";\")\nprint(rows[1][0], int(rows[1][1]) + 1)",
     "Ada 43"
    ],
    [
     "h",
     [
      "API",
      "API",
      "API"
     ]
    ],
    [
     "p",
     [
      "Use a single ASCII separator. Quoted fields can contain line breaks. Inside a quoted field, two quotes encode one.",
      "Разделитель — один символ ASCII. В кавычках допустимы переносы строк. Две кавычки внутри поля обозначают одну.",
      "Роздільник — один символ ASCII. У лапках допустимі перенесення рядків. Дві лапки всередині поля означають одну."
     ]
    ],
    [
     "api",
     "csv"
    ]
   ]
  },
  "canvas": {
   "title": [
    "Drawing in 2D",
    "Рисование в 2D",
    "Малювання у 2D"
   ],
   "group": 3,
   "blocks": [
    [
     "p",
     [
      "Canvas uses Metal on macOS and OpenGL through raylib on Windows and Linux.",
      "Canvas использует Metal на macOS и OpenGL через raylib на Windows и Linux.",
      "Canvas використовує Metal на macOS і OpenGL через raylib на Windows і Linux."
     ]
    ],
    [
     "h",
     [
      "Your first window",
      "Первое окно",
      "Перше вікно"
     ]
    ],
    [
     "code",
     "main.cel",
     "from canvas import *\n\nwindow(\"Hello\", 480, 320)\nclear(0x141627)\ncircle(240, 130, 70, 0x966AFF)\ntext(\"Hello, Celer!\", 170, 230, 24)",
     ""
    ],
    [
     "p",
     [
      "The origin is the top left. X increases to the right and Y downwards. Position circles by their centers and rectangles by their top left corners. A static picture stays open until you close the window.",
      "Начало координат в левом верхнем углу. X растёт вправо, Y вниз. Круг задаётся центром, прямоугольник — левым верхним углом. Окно со статичной картинкой остаётся открытым до закрытия.",
      "Початок координат у лівому верхньому куті. X зростає праворуч, Y донизу. Коло задається центром, прямокутник — лівим верхнім кутом. Вікно зі статичним малюнком лишається відкритим до закриття."
     ]
    ],
    [
     "h",
     [
      "Build a counter",
      "Создаём счётчик",
      "Створюємо лічильник"
     ]
    ],
    [
     "p",
     [
      "Draw the interface every frame. A button returns true once when the press and release both fall inside its bounds.",
      "Рисуйте интерфейс каждый кадр. Кнопка возвращает true один раз, когда нажатие и отпускание произошли внутри её границ.",
      "Малюйте інтерфейс кожного кадру. Кнопка повертає true один раз, коли натискання й відпускання відбулися в її межах."
     ]
    ],
    [
     "code",
     "main.cel",
     "import canvas as c\n\nc.window(\"Counter\", 400, 240)\nvar count = 0\nwhile c.frame():\n    c.clear()\n    c.text(\"Clicks: {count}\", 130, 58, 26)\n    if c.button(\"Add 1\", 130, 128):\n        count++",
     ""
    ],
    [
     "h",
     [
      "More examples",
      "Другие примеры",
      "Інші приклади"
     ]
    ],
    [
     "extra",
     "preview"
    ],
    [
     "extra",
     "Canvas"
    ]
   ]
  },
  "motion": {
   "title": [
    "Objects & animation",
    "Объекты и анимация",
    "Об’єкти й анімація"
   ],
   "group": 3,
   "blocks": [
    [
     "p",
     [
      "Lowercase `text()` draws for one frame. Uppercase `Text()` creates an editable object. Combine both approaches in one window.",
      "Вызов `text()` рисует текст на один кадр. Конструктор `Text()` создаёт редактируемый объект. Оба подхода работают в одном окне.",
      "Виклик `text()` малює текст на один кадр. Конструктор `Text()` створює редагований об’єкт. Обидва підходи працюють в одному вікні."
     ]
    ],
    [
     "h",
     [
      "Edit a label",
      "Изменение надписи",
      "Зміна напису"
     ]
    ],
    [
     "p",
     [
      "Create the objects before the loop. Press Space to change the label and move the ball.",
      "Создайте объекты до цикла. Нажмите пробел, чтобы изменить текст и переместить шар.",
      "Створіть об’єкти до циклу. Натисніть пробіл, щоб змінити текст і перемістити кульку."
     ]
    ],
    [
     "code",
     "main.cel",
     "from canvas import *\n\nlet app = Window(\"Motion\", 560, 320)\nvar label = Text(\"Ready\", 40, 34, 30)\nvar ball = Circle(64, 140, 20, 0x73EAD1)\nwhile app.running():\n    clear(0x121321)\n    line(64, 140, 480, 140, 0x383852, 6)\n    if pressed(\"space\"):\n        label.text = \"Moving\"\n        label.fadeIn(0.25)\n        ball.animate(x=480, duration=0.6, easing=\"easeOut\")",
     ""
    ],
    [
     "h",
     [
      "Transitions",
      "Переходы",
      "Переходи"
     ]
    ],
    [
     "p",
     [
      "Durations use seconds. Choose `linear`, `smooth`, `easeIn` or `easeOut`. A new animation replaces an existing one on the same property. Call `stopAnimation()` before dragging an object manually.",
      "Длительность указывается в секундах. Доступны `linear`, `smooth`, `easeIn` и `easeOut`. Новая анимация заменяет предыдущую для того же свойства. Перед перетаскиванием вызовите `stopAnimation()`.",
      "Тривалість задається в секундах. Доступні `linear`, `smooth`, `easeIn` та `easeOut`. Нова анімація замінює попередню для тієї ж властивості. Перед перетягуванням викличте `stopAnimation()`."
     ]
    ],
    [
     "note",
     [
      "Copies of a handle share the object. Hide it with `visible = false`. Calling `remove()` invalidates all its handles.",
      "Копии ссылки указывают на один объект. Для скрытия задайте `visible = false`. Вызов `remove()` делает все ссылки на объект недействительными.",
      "Копії посилання вказують на один об’єкт. Щоб приховати його, задайте `visible = false`. Виклик `remove()` робить усі посилання на об’єкт недійсними."
     ]
    ]
   ]
  },
  "input": {
   "title": [
    "Input & frame timing",
    "Ввод и время кадра",
    "Введення й час кадру"
   ],
   "group": 3,
   "blocks": [
    [
     "p",
     [
      "Use one-shot events for actions such as jumping and held states for continuous motion.",
      "Для прыжка используйте событие нажатия, для движения — состояние удержания.",
      "Для стрибка використовуйте подію натискання, для руху — стан утримання."
     ]
    ],
    [
     "h",
     [
      "Keyboard and mouse",
      "Клавиатура и мышь",
      "Клавіатура й миша"
     ]
    ],
    [
     "extra",
     "input"
    ],
    [
     "p",
     [
      "Mouse buttons are left (0), right (1) and middle (2). A short tap may trigger both press and release in one frame. `scroll_y()` sums vertical scrolling for this frame.",
      "Кнопки мыши — левая (0), правая (1) и средняя (2). Быстрый клик может дать оба события за один кадр. Функция `scroll_y()` суммирует вертикальную прокрутку за кадр.",
      "Кнопки миші — ліва (0), права (1) і середня (2). Швидкий клік може дати обидві події за кадр. Функція `scroll_y()` підсумовує вертикальне прокручування за кадр."
     ]
    ],
    [
     "h",
     [
      "Frame rate",
      "Частота кадров",
      "Частота кадрів"
     ]
    ],
    [
     "p",
     [
      "Multiply units per second by `delta()` to keep movement consistent. Hold an arrow key to move and press Space to reset.",
      "Умножайте скорость в единицах в секунду на `delta()`. Удерживайте стрелку для движения, нажмите пробел для сброса позиции.",
      "Множте швидкість в одиницях за секунду на `delta()`. Утримуйте стрілку для руху, натисніть пробіл для скидання позиції."
     ]
    ],
    [
     "code",
     "main.cel",
     "import canvas as c\nc.window(\"Input\", 600, 240)\nvar x = 300.0\nwhile c.frame(0):\n    c.clear()\n    if c.key(\"right\"):\n        x += 180.0 * c.delta()\n    if c.key(\"left\"):\n        x -= 180.0 * c.delta()\n    if c.pressed(\"space\"):\n        x = 300.0\n    c.circle(x, 120, 20)\n    c.text(\"FPS {c.fps()}\", 20, 20)",
     ""
    ],
    [
     "note",
     [
      "`frame()` targets 60 FPS. `frame(0)` removes the software delay and display sync. macOS may still pace presentation. `fps()` counts submissions over at least half a second and starts at zero.",
      "Цель `frame()` — 60 FPS. Вызов `frame(0)` снимает программную задержку и синхронизацию. macOS всё ещё может ограничивать вывод. Счётчик `fps()` измеряет отправку кадров за интервал от полусекунды и начинает с нуля.",
      "Ціль `frame()` — 60 FPS. Виклик `frame(0)` знімає програмну затримку й синхронізацію. macOS усе ще може обмежувати виведення. Лічильник `fps()` вимірює надсилання кадрів за інтервал від пів секунди й починає з нуля."
     ]
    ]
   ]
  },
  "models": {
   "title": [
    "Textures & 3D",
    "Текстуры и 3D",
    "Текстури й 3D"
   ],
   "group": 3,
   "blocks": [
    [
     "p",
     [
      "Open the window first. Load textures and geometry once before rendering. Download the assets with [Canvas examples](canvas).",
      "Сначала откройте окно. Загрузите текстуры и геометрию один раз до цикла. Ресурсы доступны в [примерах Canvas](canvas).",
      "Спочатку відкрийте вікно. Завантажте текстури й геометрію один раз перед циклом. Ресурси доступні у [прикладах Canvas](canvas)."
     ]
    ],
    [
     "h",
     [
      "Camera",
      "Камера",
      "Камера"
     ]
    ],
    [
     "p",
     [
      "In 3D, positive Y points up. Aim the camera at the origin and use elapsed seconds for rotation in radians.",
      "В 3D ось Y направлена вверх. Направьте камеру на начало координат и используйте прошедшее время для вращения в радианах.",
      "У 3D вісь Y спрямована вгору. Спрямуйте камеру на початок координат і використовуйте час для обертання в радіанах."
     ]
    ],
    [
     "code",
     "main.cel",
     "import canvas as c\nc.window(\"Spin\")\nwhile c.frame():\n    c.clear()\n    c.camera(3, 2, 5)\n    c.cube(0, 0, 0, 2, ry=c.time())",
     ""
    ],
    [
     "h",
     [
      "OBJ · MTL · STL",
      "OBJ · MTL · STL",
      "OBJ · MTL · STL"
     ]
    ],
    [
     "p",
     [
      "Place this file beside the extracted `assets` directory. Hold the arrows to turn the prism. An OBJ resolves the MTL relative to itself. The MTL resolves its texture the same way.",
      "Положите файл рядом с распакованной папкой `assets`. Вращайте призму стрелками. OBJ ищет MTL относительно себя. MTL так же ищет текстуру.",
      "Покладіть файл поруч із розпакованою папкою `assets`. Обертайте призму стрілками. OBJ шукає MTL відносно себе. MTL так само шукає текстуру."
     ]
    ],
    [
     "code",
     "prism.cel",
     "// Load once. Instances share geometry and textures.\nimport canvas as c\n\nlet app = c.Window(\"Canvas   /   Prism\", 760, 500)\nlet tile = c.Texture(\"assets/aurora.png\")\nvar gem = c.Model(\"assets/prism.obj\")\nvar badge = c.Sprite(tile, 32, 28, 34, 34)\nlet title = c.Text(\"PRISM\", 82, 33, 20)\nlet spin = c.Button(\"Spin\", 32, 420)\ngem.rx = 0.18\ngem.ry = 0.55\ngem.fadeIn(0.5)\nwhile app.running():\n    c.clear(0x101220)\n    c.image(tile, 32, 82, 112, 3)\n    c.text(\"Hold arrows to turn   /   Scroll to scale\", 194, 432, 15, 0xC0C2EA)\n    if c.key(\"left\"):\n        gem.ry -= c.delta() * 1.6\n    if c.key(\"right\"):\n        gem.ry += c.delta() * 1.6\n    if spin.clicked():\n        gem.rotateTo(0.18, gem.ry + 6.283185, 0, 1.2)\n    let zoom = gem.scale + c.scroll_y() * 0.01\n    if zoom > 0.25 and zoom < 1.55:\n        gem.scale = zoom\n    badge.angle = gem.ry",
     ""
    ],
    [
     "note",
     [
      "Use `Mesh` once and `mesh()` per instance for repeated geometry. The importer supports flat shading, diffuse colors and plain `map_Kd` paths. Skeletal animation and PBR are unavailable.",
      "Для повторяющихся объектов загрузите `Mesh` один раз и вызывайте `mesh()` для каждого экземпляра. Поддержаны плоское затенение, диффузный цвет и простые пути `map_Kd`. Скелетной анимации и PBR пока нет.",
      "Для повторюваних об’єктів завантажте `Mesh` один раз і викликайте `mesh()` для кожного екземпляра. Підтримуються пласке затінення, дифузний колір і прості шляхи `map_Kd`. Скелетної анімації та PBR поки немає."
     ]
    ]
   ]
  },
  "audio": {
   "title": [
    "Sound & music",
    "Звук и музыка",
    "Звук і музика"
   ],
   "group": 3,
   "blocks": [
    [
     "p",
     [
      "Each `Sound` or `Music` handle owns one player. Keep separate handles for overlapping playback. Common formats include WAV, AIFF, MP3 and AAC in M4A.",
      "Каждый объект `Sound` или `Music` управляет одним проигрывателем. Для одновременного звучания нужны разные объекты. Подходят WAV, AIFF, MP3 и AAC в M4A.",
      "Кожен об’єкт `Sound` або `Music` керує одним програвачем. Для одночасного звучання потрібні різні об’єкти. Підійдуть WAV, AIFF, MP3 та AAC у M4A."
     ]
    ],
    [
     "h",
     [
      "Playback",
      "Воспроизведение",
      "Відтворення"
     ]
    ],
    [
     "p",
     [
      "Open `sound.cel` in the Canvas archive. Press Space to play a tap. `play()` restarts playback, `resume()` continues after a pause and `stop()` rewinds.",
      "Откройте `sound.cel` из архива Canvas. Нажмите пробел для щелчка. Вызов `play()` запускает звук сначала, `resume()` продолжает с паузы, `stop()` возвращает к началу.",
      "Відкрийте `sound.cel` з архіву Canvas. Натисніть пробіл для клацання. Виклик `play()` запускає звук спочатку, `resume()` продовжує після паузи, `stop()` повертає на початок."
     ]
    ],
    [
     "extra",
     "Canvas"
    ],
    [
     "code",
     "sound.cel",
     "// Each player has its own volume. Replace the loop path with your own track.\nimport canvas as c\n\nlet app = c.Window(\"Canvas   /   Sound\", 540, 290)\nlet tap = c.Sound(\"assets/tap.wav\")\nlet track = c.Music(\"assets/tap.wav\")\nlet pad = c.Button(\"Tap\", 40, 168)\nlet playLoop = c.Button(\"Loop\", 200, 168)\nlet stop = c.Button(\"Stop\", 360, 168, color=0x373956)\nvar label = c.Text(\"Click a pad\", 40, 48, 32)\nfunc trigger():\n    tap.play()\n    label.text = \"Tap\"\n    label.fadeIn(0.12)\n\npad.onClick(trigger)\ntrack.volume(0.2)\nwhile app.running():\n    c.clear(0x121321)\n    c.text(\"Space   Tap     /     Right click   Stop\", 40, 102, 15, 0xBABFE4)\n    if c.pressed(\"space\"):\n        trigger()\n    if playLoop.clicked():\n        track.play(repeat=true)\n        label.text = \"Playing loop\"\n    if stop.clicked() or c.mouse_pressed(1):\n        track.stop()\n        label.text = \"Stopped\"",
     ""
    ]
   ]
  },
  "api": {
   "title": [
    "Canvas API",
    "Canvas API",
    "Canvas API"
   ],
   "group": 3,
   "blocks": [
    [
     "p",
     [
      "Look up a name with the search field. Parentheses contain parameter names, types and defaults. The return type follows the closing parenthesis.",
      "Ищите имя через строку поиска. В скобках указаны параметры, типы и значения по умолчанию. После скобок идёт тип результата.",
      "Шукайте ім’я через поле пошуку. У дужках наведено параметри, типи й типові значення. Після дужок іде тип результату."
     ]
    ],
    [
     "h",
     [
      "Functions & constructors",
      "Функции и конструкторы",
      "Функції та конструктори"
     ]
    ],
    [
     "api",
     "canvas"
    ],
    [
     "h",
     [
      "Object properties",
      "Свойства объектов",
      "Властивості об’єктів"
     ]
    ],
    [
     "api",
     "fields"
    ],
    [
     "h",
     [
      "Methods",
      "Методы",
      "Методи"
     ]
    ],
    [
     "p",
     [
      "For `animate`, omit any position or opacity parameter you want to keep unchanged.",
      "В `animate` пропускайте координаты и прозрачность, которые нужно оставить без изменений.",
      "В `animate` пропускайте координати й прозорість, які потрібно лишити без змін."
     ]
    ],
    [
     "api",
     "methods"
    ]
   ]
  },
  "studio": {
   "title": [
    "Editor workflow",
    "Работа в редакторе",
    "Робота в редакторі"
   ],
   "group": 4,
   "blocks": [
    [
     "p",
     [
      "Choose a project folder in the welcome window. The file tree, tabs and console belong to that project window.",
      "Выберите папку проекта в стартовом окне. Дерево файлов, вкладки и консоль относятся к окну этого проекта.",
      "Виберіть папку проєкту у стартовому вікні. Дерево файлів, вкладки й консоль належать вікну цього проєкту."
     ]
    ],
    [
     "h",
     [
      "File · Project",
      "File · Project",
      "File · Project"
     ]
    ],
    [
     "p",
     [
      "Choose File to run the current tab. Choose Project to run the entry point even while editing another module. Set the path relative to the project root in `celer.toml`.",
      "В режиме File запускается текущая вкладка. В режиме Project запускается точка входа, даже если вы правите другой модуль. Путь в `celer.toml` задаётся от корня проекта.",
      "У режимі File запускається поточна вкладка. У режимі Project запускається точка входу, навіть якщо ви редагуєте інший модуль. Шлях у `celer.toml` задається від кореня проєкту."
     ]
    ],
    [
     "code",
     "celer.toml",
     "[package]\nname = \"Route\"\nversion = \"0.1.0\"\n\n[build]\nentry = \"src/main.cel\"\ntarget = \"native\"",
     ""
    ],
    [
     "h",
     [
      "Keyboard shortcuts",
      "Горячие клавиши",
      "Клавіатурні скорочення"
     ]
    ],
    [
     "extra",
     "keys"
    ],
    [
     "p",
     [
      "Open Help → Celer Docs or click the book icon. Press F1 on a function for context help. On keyboards with brightness controls, use Fn + F1. For a function in the current file Studio shows the signature and preceding `///` comments.",
      "Откройте «Справка → Celer Docs» или нажмите на значок книги. F1 на имени функции открывает контекстную справку. Если клавиша меняет яркость, нажмите Fn + F1. Для функций текущего файла Studio покажет сигнатуру и комментарии `///` над объявлением.",
      "Відкрийте «Довідка → Celer Docs» або натисніть значок книги. F1 на імені функції відкриває контекстну довідку. Якщо клавіша змінює яскравість, натисніть Fn + F1. Для функцій поточного файлу Studio покаже сигнатуру та коментарі `///` над оголошенням."
     ]
    ],
    [
     "h",
     [
      "Project files",
      "Файлы проекта",
      "Файли проєкту"
     ]
    ],
    [
     "p",
     [
      "Right-click a file or folder to reveal it in Finder. Double-click the empty title bar to maximize the window. To change the editor language, open Settings with ⌘ ,.",
      "Нажмите правой кнопкой на файл или папку для показа в Finder. Двойной щелчок по свободной области заголовка разворачивает окно. Смена языка доступна в настройках по ⌘ ,.",
      "Клацніть правою кнопкою файл або папку для показу у Finder. Подвійне клацання вільної ділянки заголовка розгортає вікно. Зміна мови доступна в налаштуваннях за ⌘ ,."
     ]
    ]
   ]
  },
  "errors": {
   "title": [
    "Fixing errors",
    "Исправление ошибок",
    "Виправлення помилок"
   ],
   "group": 4,
   "blocks": [
    [
     "p",
     [
      "Read the file name, line and column first. Fix the earliest error and run the check again.",
      "Сначала найдите имя файла, строку и столбец. Исправьте первую ошибку и повторите проверку.",
      "Спочатку знайдіть ім’я файлу, рядок і стовпець. Виправте першу помилку й повторіть перевірку."
     ]
    ],
    [
     "h",
     [
      "E0203",
      "E0203",
      "E0203"
     ]
    ],
    [
     "p",
     [
      "Dividing with `/` produces a float. Comparing it with a runtime 64-bit integer may lose precision. For a whole-number threshold use `div` and check the rounding you want.",
      "Деление через `/` даёт дробное число. При сравнении с 64-битным целым возможна потеря точности. Для целочисленного порога используйте `div` и проверьте округление.",
      "Ділення через `/` дає дробове число. Порівняння з 64-бітним цілим може призвести до втрати точності. Для цілого порога використовуйте `div` і перевірте округлення."
     ]
    ],
    [
     "code",
     "main.cel",
     "var score = 76\nprint(score >= 100 div 2)",
     "true"
    ],
    [
     "h",
     [
      "Unknown name",
      "Неизвестное имя",
      "Невідоме ім’я"
     ]
    ],
    [
     "p",
     [
      "In this example change the last `count` to `coutn`. Put the cursor on the error and press ⌥ Enter. Review any suggested replacement before accepting it. Undo with ⌘ Z.",
      "В последней строке замените `count` на `coutn`. Поставьте курсор на ошибку и нажмите ⌥ Enter. Проверьте предложенную замену перед применением. Отмена — ⌘ Z.",
      "В останньому рядку замініть `count` на `coutn`. Поставте курсор на помилку й натисніть ⌥ Enter. Перевірте запропоновану заміну перед застосуванням. Скасування — ⌘ Z."
     ]
    ],
    [
     "code",
     "main.cel",
     "let count = 42\nprint(count)",
     "42"
    ],
    [
     "h",
     [
      "Missing module",
      "Модуль не найден",
      "Модуль не знайдено"
     ]
    ],
    [
     "p",
     [
      "Check the file name and location under `src`. Try the [two-file example](modules) and check the project entry point.",
      "Проверьте имя и расположение файла в `src`. Сверьтесь с [примером из двух файлов](modules) и проверьте точку входа.",
      "Перевірте ім’я та розташування файлу у `src`. Звіртеся з [прикладом із двох файлів](modules) і перевірте точку входу."
     ]
    ]
   ]
  },
  "export": {
   "title": [
    "Project export",
    "Экспорт проекта",
    "Експорт проєкту"
   ],
   "group": 4,
   "blocks": [
    [
     "p",
     [
      "Open File → Export Project, choose a target and pick a destination. The first cross-build may take several minutes.",
      "Откройте «Файл → Экспорт проекта», выберите платформу и папку. Первая кросс-сборка может занять несколько минут.",
      "Відкрийте «Файл → Експорт проєкту», виберіть платформу та папку. Перша кросзбірка може тривати кілька хвилин."
     ]
    ],
    [
     "h",
     [
      "Targets",
      "Платформы",
      "Платформи"
     ]
    ],
    [
     "extra",
     "platforms"
    ],
    [
     "h",
     [
      "Resources",
      "Ресурсы",
      "Ресурси"
     ]
    ],
    [
     "p",
     [
      "Save `celer.toml` first. Export includes unsaved .cel edits. With `src/main.cel`, use `../assets/` for the project assets or `assets/` for resources inside src. Distribute the entire output folder.",
      "Сначала сохраните `celer.toml`. Экспорт учитывает несохранённые правки .cel. Для `src/main.cel` путь `../assets/` ведёт к ресурсам проекта, `assets/` — к ресурсам внутри src. Передавайте всю выходную папку.",
      "Спершу збережіть `celer.toml`. Експорт враховує незбережені зміни .cel. Для `src/main.cel` шлях `../assets/` веде до ресурсів проєкту, `assets/` — до ресурсів усередині src. Передавайте всю вихідну папку."
     ]
    ],
    [
     "note",
     [
      "Build macOS apps on a Mac. Windows and Linux builds need an OpenGL 3.3 driver. Linux requires glibc 2.31 or newer and X11 or XWayland.",
      "Собирайте приложения macOS на Mac. На Windows и Linux нужен драйвер OpenGL 3.3. Для Linux требуются glibc 2.31 или новее и X11 либо XWayland.",
      "Збирайте застосунки macOS на Mac. На Windows і Linux потрібен драйвер OpenGL 3.3. Для Linux потрібні glibc 2.31 або новіша та X11 чи XWayland."
     ]
    ],
    [
     "h",
     [
      "Export SDK",
      "Модуль экспорта",
      "Модуль експорту"
     ]
    ],
    [
     "p",
     [
      "When building Studio from source, install the cross-compiler once before the build. The bundled version already includes it.",
      "При сборке Studio из исходников установите кросс-компилятор перед сборкой. В готовой версии он уже включён.",
      "Під час збірки Studio з вихідного коду встановіть кроскомпілятор перед збіркою. У готовій версії він уже є."
     ]
    ],
    [
     "code",
     "Terminal",
     "bash Studio/install-export-sdk.sh\nbash Studio/build.sh",
     ""
    ]
   ]
  },
  "examples": {
   "title": [
    "Example projects",
    "Примеры проектов",
    "Приклади проєктів"
   ],
   "group": 5,
   "blocks": [
    [
     "p",
     [
      "All archives are included offline. Extract a project and open its folder in Studio. For the games select Project and press ⌘ Enter on macOS.",
      "Все архивы доступны офлайн. Распакуйте проект и откройте его папку в Studio. Для игр на macOS выберите Project и нажмите ⌘ Enter.",
      "Усі архіви доступні офлайн. Розпакуйте проєкт і відкрийте його папку у Studio. Для ігор на macOS виберіть Project і натисніть ⌘ Enter."
     ]
    ],
    [
     "h",
     [
      "Ember Trail 2D",
      "Ember Trail 2D",
      "Ember Trail 2D"
     ]
    ],
    [
     "extra",
     "EmberTrail2D"
    ],
    [
     "p",
     [
      "Move with A and D. Jump with Space. Collect five coins and reach the flag. Change the width of a `Ledge` in `src/level.cel` to adjust the difficulty.",
      "Двигайтесь на A и D, прыгайте пробелом. Соберите пять монет и доберитесь до флага. Измените ширину `Ledge` в `src/level.cel`, чтобы настроить сложность.",
      "Рухайтеся на A й D, стрибайте пробілом. Зберіть п’ять монет і дістаньтеся прапора. Змініть ширину `Ledge` у `src/level.cel`, щоб налаштувати складність."
     ]
    ],
    [
     "h",
     [
      "Sky Relay 3D",
      "Sky Relay 3D",
      "Sky Relay 3D"
     ]
    ],
    [
     "extra",
     "SkyRelay3D"
    ],
    [
     "p",
     [
      "Use WASD and Space. Jump between ten islands. In `src/level.cel`, adjust an `Island` position. Moving forward decreases Z.",
      "Управляйте роботом через WASD и пробел. Пройдите десять островов. Положение `Island` задаётся в `src/level.cel`. Движение вперёд уменьшает Z.",
      "Керуйте роботом через WASD і пробіл. Пройдіть десять островів. Положення `Island` задається в `src/level.cel`. Рух уперед зменшує Z."
     ]
    ],
    [
     "h",
     [
      "Canvas",
      "Canvas",
      "Canvas"
     ]
    ],
    [
     "p",
     [
      "Seven examples with textures, a mesh and a sound effect. Use File mode to run a single example.",
      "Семь примеров с текстурами, моделью и звуковым эффектом. Запускайте отдельные файлы в режиме File.",
      "Сім прикладів із текстурами, моделлю та звуковим ефектом. Запускайте окремі файли в режимі File."
     ]
    ],
    [
     "extra",
     "Canvas"
    ],
    [
     "h",
     [
      "Route",
      "Route",
      "Route"
     ]
    ],
    [
     "p",
     [
      "A console project with a geometry module. Begin with [imports](modules).",
      "Консольный проект с модулем геометрии. Начните с [импортов](modules).",
      "Консольний проєкт із модулем геометрії. Почніть з [імпорту](modules)."
     ]
    ],
    [
     "extra",
     "Route"
    ]
   ]
  },
  "roadmap": {
   "title": [
    "Roadmap",
    "Дорожная карта",
    "Дорожня карта"
   ],
   "group": 5,
   "blocks": [
    [
     "p",
     [
      "Celer is experimental. The milestones below describe intentions and may change before 1.0.",
      "Celer экспериментальный. Ниже указаны планы, которые могут измениться до 1.0.",
      "Celer експериментальний. Нижче наведено плани, які можуть змінитися до 1.0."
     ]
    ],
    [
     "extra",
     "roadmap"
    ]
   ]
  },
  "offline": {
   "title": [
    "Offline guide",
    "Чтение офлайн",
    "Читання офлайн"
   ],
   "group": 5,
   "blocks": [
    [
     "p",
     [
      "Keep the `site` folder next to `index.html`. After extracting the ZIP, open the HTML file in your browser. Search, images and all three languages work without a server.",
      "Храните папку `site` рядом с `index.html`. Распакуйте ZIP и откройте HTML в браузере. Поиск, изображения и все три языка работают без сервера.",
      "Зберігайте папку `site` поруч з `index.html`. Розпакуйте ZIP і відкрийте HTML у браузері. Пошук, зображення й усі три мови працюють без сервера."
     ]
    ],
    [
     "h",
     [
      "Navigation",
      "Навигация",
      "Навігація"
     ]
    ],
    [
     "p",
     [
      "Use ⌘ K or Ctrl K to search, arrows to choose a result and Enter to open it. Bookmark the page to save its language and section. Use the browser’s Print command to save an article as PDF.",
      "Нажмите ⌘ K или Ctrl K для поиска, выберите результат стрелками и нажмите Enter. Закладка сохраняет язык и раздел. Через печать браузера можно сохранить статью в PDF.",
      "Натисніть ⌘ K або Ctrl K для пошуку, виберіть результат стрілками й натисніть Enter. Закладка зберігає мову й розділ. Через друк браузера можна зберегти статтю у PDF."
     ]
    ]
   ]
  },
  "performance": {
   "title": [
    "How Celer runs",
    "Как работает Celer",
    "Як працює Celer"
   ],
   "group": 5,
   "blocks": [
    [
     "p",
     [
      "The compiler checks types before a program runs. It uses two paths to produce machine code, depending on the program.",
      "Компилятор проверяет типы до запуска программы. Для получения машинного кода есть два пути в зависимости от программы.",
      "Компілятор перевіряє типи перед запуском програми. Для отримання машинного коду є два шляхи залежно від програми."
     ]
    ],
    [
     "h",
     [
      "Native builds",
      "Нативная сборка",
      "Нативна збірка"
     ]
    ],
    [
     "p",
     [
      "For local builds, the compiler can emit LLVM IR directly for fixed output. Functions and runtime control flow go through C++17 and Clang with `-O2`. Module references are resolved at build time.",
      "При локальной сборке программы с заранее известным выводом компилятор может создать LLVM IR напрямую. Для функций и динамической логики он генерирует C++17 и вызывает Clang с `-O2`. Ссылки на модули разрешаются при сборке.",
      "Під час локальної збірки програми із заздалегідь відомим виведенням компілятор може створити LLVM IR напряму. Для функцій і динамічної логіки він генерує C++17 й викликає Clang з `-O2`. Посилання на модулі визначаються під час збірки."
     ]
    ],
    [
     "h",
     [
      "Allocate once",
      "Выделение памяти",
      "Виділення пам’яті"
     ]
    ],
    [
     "p",
     [
      "When you know the maximum list size, `reserve` can avoid repeated allocations. It leaves the length unchanged. In a Canvas loop, load textures and meshes before the first frame.",
      "Если известен максимальный размер списка, `reserve` помогает избежать повторного выделения памяти. Длина списка остаётся прежней. В Canvas загружайте текстуры и модели до первого кадра.",
      "Якщо відомий максимальний розмір списку, `reserve` допомагає уникнути повторного виділення пам’яті. Довжина списку залишається незмінною. У Canvas завантажуйте текстури й моделі до першого кадру."
     ]
    ],
    [
     "code",
     "main.cel",
     "var values: list[int] = []\nvalues.reserve(1000)\nprint(len(values))\nfor i in range(1000):\n    values.append(i * i)\nprint(len(values), values[-1])",
     "0\n1000 998001"
    ],
    [
     "h",
     [
      "Measure your program",
      "Замеры производительности",
      "Вимірювання швидкодії"
     ]
    ],
    [
     "p",
     [
      "Build once, run the executable several times with the same input and compare medians. Check the output too. For games, measure frame times with the same scene and resolution.",
      "Соберите программу один раз, запустите несколько раз с одинаковым вводом и сравните медианы. Сверьте результат. В играх измеряйте время кадра при одинаковой сцене и разрешении.",
      "Зберіть програму один раз, запустіть кілька разів з однаковими даними та порівняйте медіани. Звірте результат. В іграх вимірюйте час кадру на однаковій сцені й роздільності."
     ]
    ],
    [
     "code",
     "Terminal",
     "celer build src/main.cel\ntime ./build/main",
     ""
    ]
   ]
  }
 },
 "api": {
  "canvas": [
   "window(title:str,width:int=800,height:int=520) void",
   "frame(fps:int=60) bool",
   "close() void",
   "width() float",
   "height() float",
   "time() float",
   "delta() float",
   "fps() int",
   "mouse_x() float",
   "mouse_y() float",
   "mouse_down(button:int=0) bool",
   "clicked() bool",
   "key(name:str) bool",
   "pressed(name:str) bool",
   "rgb(red:int,green:int,blue:int,alpha:int=255) int",
   "clear(color:int=0x10121C) void",
   "rect(x:float,y:float,width:float,height:float,color:int=0xFFFFFF,radius:float=0) void",
   "square(x:float,y:float,size:float,color:int=0xFFFFFF,radius:float=0) void",
   "circle(x:float,y:float,radius:float,color:int=0xFFFFFF) void",
   "line(x1:float,y1:float,x2:float,y2:float,color:int=0xFFFFFF,thickness:float=2) void",
   "triangle(x1:float,y1:float,x2:float,y2:float,x3:float,y3:float,color:int=0xFFFFFF) void",
   "text(label:str,x:float,y:float,size:float=20,color:int=0xFFFFFF) void",
   "button(label:str,x:float,y:float,width:float=140,height:float=44,color:int=0x7044ED) bool",
   "camera(x:float,y:float,z:float,target_x:float=0,target_y:float=0,target_z:float=0) void",
   "cube(x:float,y:float,z:float,size:float,color:int=0x9363FF,rx:float=0,ry:float=0,rz:float=0) void",
   "box(x:float,y:float,z:float,width:float,height:float,depth:float,color:int=0x9363FF,rx:float=0,ry:float=0,rz:float=0) void",
   "triangle3d(x1:float,y1:float,z1:float,x2:float,y2:float,z2:float,x3:float,y3:float,z3:float,color:int=0xFFFFFF) void",
   "released(name:str) bool",
   "mouse_pressed(button:int=0) bool",
   "mouse_released(button:int=0) bool",
   "scroll_x() float",
   "scroll_y() float",
   "Window(title:str,width:int=800,height:int=520) Window",
   "Text(text:str,x:float,y:float,size:float=20,color:int=0xFFFFFF) Text",
   "Button(text:str,x:float,y:float,width:float=140,height:float=44,color:int=0x7044ED) Button",
   "Circle(x:float,y:float,radius:float,color:int=0xFFFFFF) Circle",
   "Rect(x:float,y:float,width:float,height:float,color:int=0xFFFFFF,radius:float=0) Rect",
   "Square(x:float,y:float,size:float,color:int=0xFFFFFF,radius:float=0) Square",
   "Line(x:float,y:float,x2:float,y2:float,color:int=0xFFFFFF,thickness:float=2) Line",
   "Cube(x:float,y:float,z:float,size:float,color:int=0x9363FF) Cube",
   "Texture(path:str) Texture",
   "image(texture:Texture,x:float,y:float,width:float=0,height:float=0,angle:float=0,opacity:float=1,flip:bool=false) void",
   "Sprite(texture:Texture,x:float,y:float,width:float=0,height:float=0) Sprite",
   "Mesh(path:str) Mesh",
   "mesh(asset:Mesh,x:float,y:float,z:float,rx:float=0,ry:float=0,rz:float=0,sx:float=1,sy:float=1,sz:float=1) void",
   "Model(path:str,x:float=0,y:float=0,z:float=0,scale:float=1) Model",
   "Sound(path:str) Sound",
   "Music(path:str) Music"
  ],
  "math": [
   "sqrt(x:float) float",
   "sin(x:float) float",
   "cos(x:float) float",
   "tan(x:float) float",
   "floor(x:float) float",
   "ceil(x:float) float",
   "round(x:float) float",
   "exp(x:float) float",
   "log(x:float) float"
  ],
  "fs": [
   "read(path:str) str",
   "read_text(path:str) str",
   "write(path:str,text:str) void",
   "write_text(path:str,text:str) void",
   "append(path:str,text:str) void",
   "read_bytes(path:str) list[u8]",
   "write_bytes(path:str,data:list[u8]) void",
   "write_bytes(path:str,data:list[int]) void",
   "append_bytes(path:str,data:list[u8]) void",
   "append_bytes(path:str,data:list[int]) void",
   "read_lines(path:str) list[str]",
   "write_lines(path:str,lines:list[str]) void",
   "exists(path:str) bool",
   "is_file(path:str) bool",
   "is_dir(path:str) bool",
   "mkdir(path:str) void",
   "rmdir(path:str) void",
   "list_dir(path:str) list[str]",
   "remove(path:str) void",
   "copy(source:str,target:str) void",
   "move(source:str,target:str) void",
   "rename(source:str,target:str) void",
   "size(path:str) int",
   "modified(path:str) int",
   "temp_dir() str",
   "open(path:str,mode:str=\"r\",buffer_size:int=65536) File",
   "File.has_next() bool",
   "File.read_line() str",
   "File.read() str",
   "File.read_bytes(count:int=65536) list[u8]",
   "File.write(text:str) void",
   "File.write_line(text:str) void",
   "File.write_bytes(data:list[u8]) void",
   "File.write_bytes(data:list[int]) void",
   "File.tell() int",
   "File.seek(offset:int) void",
   "File.flush() void",
   "File.close() void",
   "File.closed() bool"
  ],
  "path": [
   "join(base:str,part:str) str",
   "join(base:str,part:str,leaf:str) str",
   "name(path:str) str",
   "parent(path:str) str",
   "stem(path:str) str",
   "extension(path:str) str",
   "with_extension(path:str,extension:str) str",
   "normalize(path:str) str",
   "absolute(path:str) str",
   "relative(path:str,base:str) str",
   "is_absolute(path:str) bool",
   "cwd() str"
  ],
  "csv": [
   "parse(text:str,delimiter:str=\",\") list[list[str]]",
   "stringify(rows:list[list[str]],delimiter:str=\",\") str",
   "read(path:str,delimiter:str=\",\") list[list[str]]",
   "write(path:str,rows:list[list[str]],delimiter:str=\",\") void"
  ],
  "json": [
   "parse(text:str) Json",
   "read(path:str) Json",
   "stringify(value:Json) str",
   "write(path:str,value:Json) void",
   "object() Json",
   "array() Json",
   "Json.get(key:str) Json",
   "Json.at(index:int) Json",
   "Json.has(key:str) bool",
   "Json.keys() list[str]",
   "Json.size() int",
   "Json.kind() str",
   "Json.as_str() str",
   "Json.as_int() int",
   "Json.as_float() float",
   "Json.as_bool() bool",
   "Json.set(key:str,value:str) void",
   "Json.push(value:str) void",
   "Json.set(key:str,value:int) void",
   "Json.push(value:int) void",
   "Json.set(key:str,value:float) void",
   "Json.push(value:float) void",
   "Json.set(key:str,value:bool) void",
   "Json.push(value:bool) void",
   "Json.set(key:str,value:Json) void",
   "Json.push(value:Json) void"
  ],
  "toml": [
   "parse(text:str) Toml",
   "read(path:str) Toml",
   "stringify(value:Toml) str",
   "write(path:str,value:Toml) void",
   "object() Toml",
   "array() Toml",
   "Toml.get(key:str) Toml",
   "Toml.at(index:int) Toml",
   "Toml.has(key:str) bool",
   "Toml.keys() list[str]",
   "Toml.size() int",
   "Toml.kind() str",
   "Toml.as_str() str",
   "Toml.as_int() int",
   "Toml.as_float() float",
   "Toml.as_bool() bool",
   "Toml.set(key:str,value:str) void",
   "Toml.push(value:str) void",
   "Toml.set(key:str,value:int) void",
   "Toml.push(value:int) void",
   "Toml.set(key:str,value:float) void",
   "Toml.push(value:float) void",
   "Toml.set(key:str,value:bool) void",
   "Toml.push(value:bool) void",
   "Toml.set(key:str,value:Toml) void",
   "Toml.push(value:Toml) void"
  ],
  "time": [
   "start() Timer",
   "Timer.ms() float",
   "Timer.seconds() float",
   "sleep(seconds:float) void",
   "now() float"
  ],
  "random": [
   "seed(value:int) void",
   "int(min:int,max:int) int",
   "float() float",
   "choice(items:list[str]) str",
   "choice(items:list[int]) int"
  ],
  "datetime": [
   "now() str",
   "format(timestamp:float,pattern:str) str"
  ],
  "os": [
   "name() str",
   "env(name:str) str",
   "cwd() str",
   "pid() int"
  ],
  "regex": [
   "matches(pattern:str,text:str) bool",
   "search(pattern:str,text:str) bool",
   "replace(pattern:str,text:str,replacement:str) str"
  ],
  "color": [
   "rgb(r:int,g:int,b:int) int",
   "hex(value:int) str",
   "from_hex(text:str) int",
   "hsv(h:float,s:float,v:float) int",
   "mix(a:int,b:int,t:float) int"
  ],
  "vector": [
   "vec2(x:float,y:float) list[float]",
   "vec3(x:float,y:float,z:float) list[float]",
   "vec4(x:float,y:float,z:float,w:float) list[float]",
   "dot(a:list[float],b:list[float]) float",
   "length(a:list[float]) float",
   "normalize(a:list[float]) list[float]",
   "add(a:list[float],b:list[float]) list[float]",
   "cross(a:list[float],b:list[float]) list[float]"
  ],
  "matrix": [
   "identity(n:int) list[list[float]]",
   "scale(x:float,y:float) list[list[float]]",
   "rotation(angle:float) list[list[float]]",
   "translate(x:float,y:float) list[list[float]]",
   "transform(m:list[list[float]],v:list[float]) list[float]",
   "multiply(a:list[list[float]],b:list[list[float]]) list[list[float]]"
  ],
  "log": [
   "info(message:str) void",
   "warn(message:str) void",
   "error(message:str) void"
  ],
  "uuid": [
   "v4() str"
  ],
  "methods": [
   "Window  ·  running(fps:int=60) bool",
   "Window  ·  quit() void",
   "Button  ·  clicked() bool",
   "Button  ·  hovered() bool",
   "Text, Button, Circle, Rect, Square, Line, Cube, Sprite, Model  ·  animate(x:float,y:float,duration:float=0.3,opacity:float,easing:str=\"smooth\") void",
   "Text, Button, Circle, Rect, Square, Line, Cube, Sprite, Model  ·  fadeIn(duration:float=0.3) void",
   "Text, Button, Circle, Rect, Square, Line, Cube, Sprite, Model  ·  fadeOut(duration:float=0.3) void",
   "Text, Button, Circle, Rect, Square, Line, Cube, Sprite, Model  ·  stopAnimation() void",
   "Text, Button, Circle, Rect, Square, Line, Cube, Sprite, Model  ·  remove() void",
   "Model, Cube  ·  rotateTo(rx:float,ry:float,rz:float,duration:float=0.3) void",
   "Music, Sound  ·  play(repeat:bool=false) void",
   "Music, Sound  ·  pause() void",
   "Music, Sound  ·  resume() void",
   "Music, Sound  ·  stop() void",
   "Music, Sound  ·  playing() bool",
   "Music, Sound  ·  volume(level:float) void",
   "Music, Sound  ·  seek(seconds:float) void",
   "Music, Sound  ·  duration() float",
   "Button  ·  onClick(handler:func) void"
  ],
  "fields": [
   "Text  ·  x:float, y:float, text:str, size:float, color:int, visible:bool, opacity:float",
   "Button  ·  x:float, y:float, text:str, width:float, height:float, color:int, visible:bool, opacity:float",
   "Circle  ·  x:float, y:float, radius:float, color:int, visible:bool, opacity:float",
   "Rect  ·  x:float, y:float, width:float, height:float, radius:float, color:int, visible:bool, opacity:float",
   "Square  ·  x:float, y:float, size:float, radius:float, color:int, visible:bool, opacity:float",
   "Line  ·  x:float, y:float, x2:float, y2:float, thickness:float, color:int, visible:bool, opacity:float",
   "Cube  ·  x:float, y:float, z:float, size:float, rx:float, ry:float, rz:float, color:int, visible:bool, opacity:float",
   "Texture  ·  width:float, height:float",
   "Sprite  ·  x:float, y:float, width:float, height:float, angle:float, visible:bool, opacity:float",
   "Model  ·  x:float, y:float, z:float, scale:float, rx:float, ry:float, rz:float, visible:bool, opacity:float"
  ]
 },
 "version": "0.1.3"
};
