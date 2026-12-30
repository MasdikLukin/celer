# Экспорт проектов из Celer Studio

Откройте папку проекта и выберите **File → Export Project…** или кнопку со стрелкой вверх рядом с Run. Выберите платформу и папку назначения. Studio покажет результат в Finder. Для первого запуска кросс-компилятора может понадобиться несколько минут.

| Платформа | Архитектура | Консоль | Canvas |
|---|---|---|---|
| macOS | Apple Silicon, arm64 | Исполняемый файл Mach-O | Приложение .app |
| Windows | x86-64 | PE32+ .exe | OpenGL 3.3 |
| Linux | x86-64 | ELF, glibc 2.31+ | OpenGL 3.3 |

## Содержимое сборки

- Studio использует поле `entry` раздела `[build]` в сохранённом `celer.toml`. По умолчанию это `src/main.cel`. Выбранная вкладка и режим File/Project на экспорт не влияют.
- В компиляцию входят несохранённые изменения открытых файлов Celer. Сам экспорт не записывает их обратно в проект.
- Для точки входа `src/main.cel` храните ресурсы в `assets/` и обращайтесь к ним через `../assets/`. Поддерживается и папка `src/assets/` с путями `assets/...`. У нестандартной точки входа её собственный каталог ресурсов так же переносится в `src/assets/`. Произвольные файлы вне этих каталогов не копируются. Скрытые файлы и исходники .cel пропускаются, символьные ссылки в ресурсах не поддерживаются.
- Результат создаётся в новой папке вида `MyProject-windows`. Чтобы сохранить предыдущий экспорт, Studio откажется перезаписывать существующую папку. Передавайте всю папку с ресурсами. Консольную программу запускайте в терминале, установленные Celer и Zig на целевом компьютере не требуются.
- Приложение Canvas содержит ресурсы в `Contents/Resources`. Для распространения используйте отдельное место для изменяемых данных. Запись внутрь подписанного пакета может нарушить подпись. Studio создаёт локальную подпись ad hoc без Developer ID и нотариального заверения.
- На Mac можно собрать все три платформы. Studio для Windows и Linux экспортирует под Windows и Linux. Для macOS требуются Apple SDK и Mac.

## Сборка Studio из исходников

В уже собранной локальной Studio SDK включён. На чистой машине разработчика с macOS arm64, Rust, инструментами Xcode и Python 3 выполните из корня проекта:

```sh
bash Studio/install-export-sdk.sh
bash Studio/build.sh
```

Первый скрипт загружает Zig 0.14.1 из пакета ziglang в target/export-sdk. Второй собирает адаптеры файлового ввода-вывода под каждую архитектуру и включает Zig и его библиотеки в приложение. Для компиляции из терминала с экспортом задайте `CELER_ZIG` абсолютным путём к zig при сборке Cargo. Обычная сборка без SDK сохраняет нативные функции Celer.

```sh
export CELER_ZIG="$PWD/target/export-sdk/ziglang/zig"
cargo build --release --offline
target/release/celer export Studio/examples/src/main.cel windows
target/release/celer export Studio/examples/src/main.cel linux
target/release/celer export Studio/examples/src/main.cel macos
```

Команда CLI создаёт только бинарный файл в build/платформа. Упаковка ресурсов и создание .app выполняются в Studio.

## Проверка

```sh
out=$(mktemp -d)
swiftc Studio/Runner.swift Studio/Localization.swift Studio/Export.swift Studio/tests/ExportChecks.swift -o "$out/check"
"$out/check" "Studio/Celer Studio.app/Contents/MacOS/celer" "$out/products"
```

Проверка компилирует многомодульный пример во все три формата, запускает macOS-сборку из постороннего каталога, проверяет защиту от перезаписи и упаковывает обе игры. Запуск Windows и Linux требует отдельных целевых сред.
