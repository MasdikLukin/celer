use std::{fs, process::Command};
#[test]
fn native() {
    let root = std::env::temp_dir().join(format!("Celer test {}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let cli = |cmd: &str| {
        Command::new(env!("CARGO_BIN_EXE_celer"))
            .current_dir(&root)
            .args([cmd, "hello.cel"])
            .output()
            .unwrap()
    };
    let file = root.join("hello.cel");
    fs::write(&file, "print(\"Hello, World!\")\nprint(\"Привет 100% 🚀\")").unwrap();
    let expected = "Hello, World!\nПривет 100% 🚀\n".as_bytes();
    for cmd in ["check", "run", "build"] {
        let o = cli(cmd);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        if cmd == "run" {
            assert_eq!(o.stdout, expected)
        }
    }
    fs::write(&file, "var age = 25\nlet half = age / 2\nprint(missing)").unwrap();
    let analysis = cli("analyze");
    assert!(!analysis.status.success());
    assert_eq!(analysis.stdout, b"1\tage\ti64\n2\thalf\tf64\n");
    assert!(String::from_utf8_lossy(&analysis.stderr).contains("3:14: E0101"));
    fs::write(&file, "print(missing)").unwrap();
    assert!(!cli("run").status.success());
    assert_eq!(
        Command::new(root.join("build/hello"))
            .output()
            .unwrap()
            .stdout,
        expected
    );
    fs::remove_dir_all(root).unwrap();
}

fn flow(source: &str, command: &str) -> std::process::Output {
    flow_input(source, command, "")
}
fn flow_input(source: &str, command: &str, input: &str) -> std::process::Output {
    use std::{io::Write, process::Stdio};
    let path = std::env::temp_dir().join(format!(
        "celer-flow-{}-{:?}.cel",
        std::process::id(),
        std::thread::current().id()
    ));
    fs::write(&path, source).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_celer"))
        .arg(command)
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    fs::remove_file(path).unwrap();
    result
}
fn expect(source: &str, expected: &str) {
    let o = flow(source, "run");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(String::from_utf8(o.stdout).unwrap(), expected);
}
#[test]
fn conditions() {
    expect(
        r#"
const ok = not false and 1 < 2
var x = 3
var result: str
if x == 0:
    result = "zero"
elif 1 <= x < 5 and ok:
    result = "small"
else:
    result = "large"
print(result, "odd" if x % 2 == 1 else "even")
var z = 0
print(z == 0 or 5 div z == 1, z != 0 and 5 div z == 1)
print(1 div 0 if false else 55, x < 0 < 1 div 0)
print(false and false or true, not x == 3)
"#,
        "small odd\ntrue false\n55 false\ntrue false\n",
    )
}
#[test]
fn ranges() {
    expect(
        r#"
var total = 0
for i in 1..=5:
    for j in 0..i:
        if j == 1:
            continue
        total += j
print(total)
for i in range(6,0,-2):
    print(i, i in 0..6, i not in range(0,6,2))
for i in range(0):
    print(0)
for i in 9223372036854775807..=9223372036854775807:
    print(i)
"#,
        "16\n6 false true\n4 true false\n2 true false\n9223372036854775807\n",
    )
}
#[test]
fn while_and_post_test() {
    expect(
        r#"
var i = 0
do:
    i++
    let current = i
    if i % 2 == 0:
        continue
    print(i)
while current < 4
loop:
    if i == 2:
        break
    i--
while i > 0:
    print(i)
    i--
do:
    print("once")
while false
"#,
        "1\n3\n2\n1\nonce\n",
    )
}
#[test]
fn static_checks() {
    for code in [
        "if 1:\n    pass",
        "while 0:\n    break",
        "if true:\npass",
        "if false:\n    print(unknown)",
        "break",
        "continue",
        "else:\n    pass",
        "print(true and 1)",
        "print(1 < \"a\")",
        "for x in range(0,9,0):\n    pass",
        "if true:\n    var x = 1\nprint(x)",
        "var x: int\nif true:\n    x = 1\nprint(x)",
        "do:\n    continue\n    var ok = true\nwhile ok",
        "if true:\n    pass\n  pass",
        "for i in range(10):\n    i++",
    ] {
        let out = flow(code, "check");
        assert!(!out.status.success(), "{code}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(": E0"),
            "{code}"
        );
    }
    let out = flow("loop:\n\tpass", "check");
    assert!(out.status.success());
    let out = flow("for i in 0..3:\n    let square = i*i", "analyze");
    assert_eq!(out.stdout, b"1\ti\ti64\n2\tsquare\ti64\n");
}
#[test]
fn runtime_checks() {
    for (code, reason) in [
        ("var i: u8 = 255\nif true:\n    i++", "Переполнение"),
        ("var n = 0\nif true:\n    print(3 div n)", "Деление на ноль"),
        (
            "var n = 9007199254740993\nif true:\n    print(n/2)",
            "Потеря точности",
        ),
    ] {
        let o = flow(code, "run");
        assert!(!o.status.success());
        assert!(
            String::from_utf8_lossy(&o.stderr).contains(reason),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
}
#[test]
fn patterns() {
    expect(
        r#"
for x in 0..5:
    let label = match x:
        case 0 => "zero"
        case 1, 2 => "one or two"
        case 3..=4 => "last"
        case _ => "unknown"
    match x % 2 == 0:
        case true:
            print(label)
        case false:
            continue
match "hello":
    case "hi", "hello":
        print("hi")
    case _:
        pass
"#,
        "zero\none or two\nlast\nhi\n",
    );
    for bad in [
        "match 1:\n    case 1:\n        pass",
        "var x = match 2:\n    case _ => 1\n    case 2 => 2",
        "var x = match 2:\n    case 2 => true\n    case _ => 3",
    ] {
        assert!(!flow(bad, "check").status.success())
    }
}

#[test]
fn range_width_and_bounds() {
    expect(r#"
var upper = 4
for i in range(1, upper):
    upper = 1
    print(i)
for x in -2..=0:
    print(x)
for x in 9223372036854775806..9223372036854775807:
    print(x)
for x in 9223372036854775806..=9223372036854775807:
    print(x)
var step = -2
for x in range(-9223372036854775807, -9223372036854775808, step):
    print(x)
for x in range(9223372036854775806, 9223372036854775807, 2):
    print(x)
for x in 3..1:
    print(999)
"#,"1\n2\n3\n-2\n-1\n0\n9223372036854775806\n9223372036854775806\n9223372036854775807\n-9223372036854775807\n9223372036854775806\n");
}

#[test]
fn signed_floor_arithmetic() {
    let mut expected = String::new();
    for x in -75_i64..=75 {
        for y in -11_i64..=11 {
            if y == 0 {
                continue;
            }
            let q = x / y - i64::from(x % y != 0 && (x < 0) != (y < 0));
            expected.push_str(&format!("{} {}\n", q, x - q * y));
        }
    }
    expect("for x in -75..=75:\n    for y in -11..=11:\n        if y != 0:\n            print(x div y, x % y)",&expected);
}

#[test]
fn native_numeric_output() {
    expect(r#"
var hi = 340282366920938463463374607431768211455u128
var lo = -170141183460469231731687303715884105728i128
var n = 18446744073709551615u64
var flag = false
if not flag:
    print(hi,lo,n,flag)
    print(2.0,3.25f32,-0.0)
"#,"340282366920938463463374607431768211455 -170141183460469231731687303715884105728 18446744073709551615 false\n2.0 3.25 -0.0\n");
}

#[test]
fn checked_square_and_division_edges() {
    expect(
        "for i in range(-3037000499,3037000500,6074000998):\n    print(i*i)",
        "9223372030926249001\n9223372030926249001\n",
    );
    for x in ["3037000500", "-3037000500", "-9223372036854775808"] {
        let o = flow(&format!("var x = {x}\nif true:\n    print(x*x)"), "run");
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("Переполнение"));
    }
    for (op, d, err) in [
        ("div", -1, "Переполнение"),
        ("%", -1, "Переполнение"),
        ("%", 0, "Деление на ноль"),
    ] {
        let o = flow(
            &format!("var x = -9223372036854775808\nif true:\n    print(x {op} {d})"),
            "run",
        );
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(err));
    }
}

#[test]
fn studio_lessons() {
    expect(
        include_str!("../../Studio/examples/functions.cel"),
        "Квадрат расстояния: 36\nКвадрат расстояния: 25\n",
    );
    expect(
        include_str!("../../Studio/examples/recursion.cel"),
        "0 ! = 1\n1 ! = 1\n2 ! = 2\n3 ! = 6\n4 ! = 24\n5 ! = 120\n6 ! = 720\n",
    );
    expect(
        include_str!("../../Studio/examples/scopes.cel"),
        "Внутри блока: 30\nСнаружи: 60\n",
    );
    expect(
        include_str!("../../Studio/examples/overloads.cel"),
        "Привет, Гость\nПривет, Мир\nСумма: 42\n",
    );
    expect(
        include_str!("../../Studio/examples/mutual.cel"),
        "0 чётное\n1 нечётное\n2 чётное\n3 нечётное\n4 чётное\n5 нечётное\n",
    );
}

#[test]
fn forward_and_inferred_returns() {
    expect(
        r#"
print(square(9), fib(10))
func square(x: int) = product(x, x)
func product(a: int, b: int) = a * b
func fib(n: int):
    if n < 2:
        return n
    return fib(n-1) + fib(n-2)
"#,
        "81 55\n",
    );
}

#[test]
fn evaluations_are_ordered() {
    expect(
        r#"
var calls = 0
func next() -> int:
    calls++
    return calls
func pair(a: int, b: int) = 10 * a + b
print(pair(b=next(), a=next()))
print(0 < next() < 8, calls)
print(10 < next() < next(), calls)
print(next() - next(), calls)
print(false and next() > 0, calls)
func trace(n: int):
    print(n)
    return n
print(trace(7), trace(8))
"#,
        "21\ntrue 3\nfalse 4\n-1 6\nfalse 6\n7\n8\n7 8\n",
    )
}

#[test]
fn scope_and_branch_initialization() {
    let src = r#"
var x = 1
func get(x: int) -> int:
    var y: int
    if x < 0:
        return 0
    else:
        y = x
    if x > 0:
        let x = y + 2
        print(x)
    return y
let result = get(4)
print(x,result,get(-1))
"#;
    let o = flow(src, "check");
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("W0001"));
    expect(src, "6\n1 4 0\n");
}

#[test]
fn void_return_and_main() {
    expect(
        r#"
const LIMIT = 5
func main():
    emit(0)
    emit(LIMIT)
func emit(n: int) -> void:
    if n == 0:
        return
    print(n)
"#,
        "5\n",
    )
}

#[test]
fn invalid_functions() {
    for (source, reason) in [
        ("return 1", "вне функции"),
        ("func main():\n    pass\nprint(5)", "верхнего уровня"),
        ("print(5)\nfunc main():\n    pass", "верхнего уровня"),
        ("func main():\n    return 1", "main"),
        (
            "func main():\n    pass\nfunc main():\n    pass",
            "сигнатура",
        ),
        (
            "func f(n: int) -> int:\n    if n < 3:\n        return n",
            "Не все пути",
        ),
        ("func f() -> int:\n    return true", "преобразовать"),
        ("func f(x: int) = x\nf()", "аргументы"),
        ("func f(x: int) = x\nf(x=5, x=6)", "аргументы"),
        ("func f(x: int) = x\nf(z=5)", "аргументы"),
        ("func f(x: int) = x\nf(2.5)", "аргументы"),
        ("func f(x: int) = x\nfunc f(y: int) = y", "сигнатура"),
        ("func f(x: int, x: int) = x", "параметр"),
        (
            "func f(x: i8) = x\nfunc f(x: u8) = x\nf(1)",
            "Неоднозначный",
        ),
        ("func f():\n    pass\nprint(f())", "void"),
        ("func f(n: int):\n    n++", "Нельзя изменить"),
        ("func f(n: int):\n    let n = 1", "уже объявлена"),
        ("func f():\n    let x = 1\nprint(x)", "Неизвестное имя"),
        ("func f() = missing()", "Неизвестная функция"),
        ("func f() = f()", "тип результата"),
        ("func f():\n    func g():\n        pass", "уровне модуля"),
        (
            "func f() -> int:\n    var x: int\n    if true:\n        let x = 1\n    return x",
            "не инициализирована",
        ),
    ] {
        let o = flow(source, "check");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(
            !o.status.success() && err.contains(reason),
            "{source} : {err}"
        );
    }
}

#[test]
fn runtime_call_guards() {
    for (source, message) in [
        (
            "func forever() -> int = forever()\nprint(forever())",
            "глубина вызовов",
        ),
        (
            "print(read())\nvar x = 1\nfunc read() -> int = x",
            "Глобальная переменная",
        ),
        (
            "func add(x: int) = x + 1\nprint(add(9223372036854775807))",
            "Переполнение",
        ),
    ] {
        let o = flow(source, "run");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(
            !o.status.success() && err.contains(message),
            "{source} : {err}"
        );
    }
}

#[test]
fn resolve_overloaded_calls_for_studio() {
    let code = "func id(x: int) = x\nfunc id(x: str) = x\nprint(id(4), id(\"hello\"))";
    let o = flow(code, "analyze");
    assert!(o.status.success());
    assert_eq!(
        o.stdout,
        b"1\tid\ti64\n2\tid\tstr\n@call\t3\t9\t1\n@call\t3\t16\t2\n"
    );
}
#[test]
fn module_constants_and_parameter_defaults() {
    expect(
        "const N = 3\nfunc main():\n    print(times(7))\nfunc times(x: int, k: int = N) = x*k",
        "21\n",
    )
}

#[test]
fn text_literals() {
    expect(
        r#"print(r"C:\{name}", "{{hi}} {42:05} {255:x} {10:b} {3.14159:.2f}")
print("""one
func fake():
{2+3}""")"#,
        "C:\\{name} {hi} 00042 ff 1010 3.14\none\nfunc fake():\n5\n",
    );
}
#[test]
fn text_dialog() {
    let result = flow_input(
        r#"let s=input("Имя? ")
let n=int(input("Число? "))
print("{s} {n:05} {n:x} {n:b} {n / 4:.2f}")
print(len(s), s[-1], s[::-1], s[1:3], s[1::2])
print('🚀' in s, "aa" not in s, str(n), float("2.5"))
print(0 < int(input()) < 10, input())"#,
        "run",
        "Саша🚀\r\n42\n5\nOK\n",
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "Имя? Число? Саша🚀 00042 2a 101010 10.50\n5 🚀 🚀ашаС аш аа\ntrue true 42 2.5\ntrue OK\n"
    );
}
#[test]
fn text_diagnostics() {
    for source in [
        r#"print("{42:z}")"#,
        r#"print("{1.0:b}")"#,
        r#"print("x"[])"#,
        r#"print("x"[true])"#,
        "const x = input()",
        "print(len(3))",
        "input(5)",
        r#"print("{42")"#,
    ] {
        assert!(!flow(source, "check").status.success(), "{source}");
    }
    for (source, error) in [
        (r#"print(int("5x"))"#, "ValueError"),
        (r#"print("x"[1])"#, "Индекс"),
        (r#"print("x"[::0])"#, "Шаг"),
        ("input()", "EOFError"),
    ] {
        let o = flow(source, "run");
        assert!(
            !o.status.success() && String::from_utf8_lossy(&o.stderr).contains(error),
            "{o:?}"
        );
    }
}

#[test]
fn studio_text_lessons() {
    for (source, input, suffix) in [
        (
            include_str!("../../Studio/examples/strings.cel"),
            "",
            "Финиш → дом\n",
        ),
        (
            include_str!("../../Studio/examples/format.cel"),
            "",
            "используй { и }\n",
        ),
        (
            include_str!("../../Studio/examples/input.cel"),
            "Лена\n20\n",
            "Лена! Через год тебе будет 21.\n",
        ),
        (
            include_str!("../../Studio/examples/calculator.cel"),
            "12.5\n2\n",
            "по 6.25\n",
        ),
    ] {
        let o = flow_input(source, "run", input);
        assert!(
            o.status.success() && String::from_utf8_lossy(&o.stdout).ends_with(suffix),
            "{o:?}"
        );
    }
}

#[test]
fn collection_lessons() {
    expect(
        include_str!("../../Studio/examples/lists.cel"),
        "Баллы: [12, 21, 35]\nС конца: [35, 21, 12]\nСреднее: 22.67\n",
    );
    expect(
        include_str!("../../Studio/examples/arrays.cel"),
        "RGB [64, 128, 255]\nПоследние два канала [128, 255]\nКаналов 3\n",
    );
    expect(
        include_str!("../../Studio/examples/dictionary.cel"),
        "море: 3\nнебо: 2\nсолнце: 1\n",
    );
    expect(
        include_str!("../../Studio/examples/sets.cel"),
        "Гостей: 2\nПривет, Анна!\nПривет, Мира!\nОлег в списке? false\n",
    );
    expect(
        include_str!("../../Studio/examples/tuples.cel"),
        "Ника набрала 120 очков\n",
    );
    expect(include_str!("../../Studio/examples/comprehensions.cel"),"Квадраты: [0, 1, 4, 9, 16, 25, 36, 49, 64, 81]\nЧётные: [0, 4, 16, 36, 64]\nКопия: [0, 4, 16, 36, 64]\nОригинал: [0, 4, 16, 36, 64, 100]\nОдин список? true\n");
}

#[test]
fn collection_types_and_aliases() {
    expect(r#"func make() -> list[int] = []
func push(xs: list[int]):
    xs.append(3)
func rgb(x: array[int, 2]) -> int = x[-1]
let xs = make()
push(xs)
var ys = xs
ys[0]++
let other = xs[:]
print(xs, ys is xs, xs == other, other is not xs, rgb([10,20]))
var array1: array[int, 2] = [4,5]
var array2 = array1
array2[0] = 8
print(array1, array2)
var data: list[any] = [1, "Hello", true, 3.14]
print(data, "Hello" in data)
let rows: list[list[int]] = [
    [1, 2], // первая
    [],
]
print(rows, rows[0][1])
var flags = [false,true]
flags[0]=true
print(flags, false in flags)"#,"[4] true true true 20\n[4, 5] [8, 5]\n[1, Hello, true, 3.14] true\n[[1, 2], []] 2\n[true, true] false\n");
}

#[test]
fn collection_slices_and_generators() {
    expect(r#"func down(n: int) -> list[int]:
    return [x * x for x in range(n, -1, -2)]
let x = 99
let a = down(5)
let first, _, last = a
print(a, first, last, a[-100:999:2], a[::-1], a[:-1:-1], a[2:-4:-1])
print([i for i in range(4,0)], [i for i in 2..=4], [i for i in range(10) if i % 3 == 0])
print([[x*y for y in range(3)] for x in range(2)], x)
print([x for x in a if x in [1,9]])
let p = ("test", 5)
print(p[0], p[-1], 5 in p, "test" in p)
var total = 0
for n in (2,4,6):
    total += n
print(total)"#,"[25, 9, 1] 25 1 [25, 1] [1, 9, 25] [] [1, 9, 25]\n[] [2, 3, 4] [0, 3, 6, 9]\n[[0, 0, 0], [0, 1, 2]] 99\n[9, 1]\ntest 5 true true\n12\n");
}

#[test]
fn collection_capacity_and_iteration() {
    expect(
        r#"var a: list[int] = []
a.reserve(3)
for i in range(10000):
    a.append(i)
var table: dict[int, int] = {}
for i in range(10000):
    table[i] = a[-i-1]
var ids: set[int] = {}
for i in range(10000):
    ids.add(i)
print(len(a),table[0],table[9999],len(ids))
a.clear()
table.clear()
ids.clear()
print(a,table,ids)
let d = {"a": 1, "b": 2, "a": 3}
d.remove("b")
print(d, d == {"a": 3}, "b" not in d)
let letters = {"b","a","b"}
print([x for x in letters], letters == {"a","b"})
var xs = [1,2,3]
for x in xs:
    if x == 2:
        xs.clear()
    print(x)"#,
        "10000 9999 0 10000\n[] {} {}\n{a: 3} true true\n[b, a] true\n1\n2\n",
    );
}

#[test]
fn collection_input_order() {
    let o = flow_input(
        r#"let a = [input(), input(), input()]
print(a[int(input()):int(input())])
let d = {input(): input(), input(): input()}
print(d)
print([input() for i in range(3) if i != 1])"#,
        "run",
        "A\nB\nC\n0\n2\nx\n1\ny\n2\nleft\nright\n",
    );
    assert!(o.status.success(), "{o:?}");
    assert_eq!(o.stdout, b"[A, B]\n{x: 1, y: 2}\n[left, right]\n");
}

#[test]
fn collection_analysis() {
    let o = flow(
        "let xs = [1,2]\nvar d = {\"x\": xs}\nlet t=(true,5)\nxs.append(\"bad\")",
        "analyze",
    );
    assert!(!o.status.success());
    assert_eq!(
        o.stdout,
        b"1\txs\tlist[int]\n2\td\tdict[str, list[int]]\n3\tt\ttuple[bool, int]\n"
    );
    for src in [
        "var a = []",
        "let a = {}",
        r#"var a = [1, "text"]"#,
        "var a: array[int,2] = [1]",
        "var a: array[int,2] = [1,2]\na.append(3)",
        "var a = [1,2]\na[true]=3",
        "var a = [1]\na[0]=false",
        "var a = {1,2}\nprint(a[0])",
        r#"var a={"x":5}
a[1]=6"#,
        "let a = (1,2)\na[0]=2",
        "let a,b = (1,2,3)",
        "var a = [i for i in range(3) if i]",
        "let a = [i for i in range(3)]\nprint(i)",
        "var a = { [1]: 2 }",
        "let xs=[1]\nxs=[2]",
        "var a=[1]\na.add(2)",
    ] {
        assert!(!flow(src, "check").status.success(), "{src}");
    }
}
#[test]
fn collection_runtime_errors() {
    for (src, error) in [
        ("print([1,2][-3])", "IndexError"),
        ("var a=[1]\na[1]=0", "IndexError"),
        ("print([1,2][::0])", "Шаг"),
        ("print({1:2}[3])", "KeyError"),
        ("var a=[1]\na.remove(2)", "ValueError"),
        ("let a,b = [1]", "ValueError"),
        (
            "print([n*n for n in range(3037000500,3037000501)])",
            "Переполнение",
        ),
    ] {
        let o = flow(src, "run");
        assert!(
            !o.status.success() && String::from_utf8_lossy(&o.stderr).contains(error),
            "{src}: {o:?}"
        );
    }
}

#[test]
fn record_lessons() {
    expect(
        include_str!("../../Studio/examples/structures.cel"),
        "Player(name: Ada, score: 0)\nPlayer(name: Ada, score: 25)\n",
    );
    expect(include_str!("../../Studio/examples/methods.cel"), "5 10\n");
    expect(
        include_str!("../../Studio/examples/vectors.cel"),
        "Vector2(x: 7.0, y: 2.0)\n",
    );
    expect(
        include_str!("../../Studio/examples/colors.cel"),
        "Color.Red → Stop\nColor.Amber → Wait\nColor.Green → Go\n",
    );
    expect(
        include_str!("../../Studio/examples/shapes.cel"),
        "Shape.Circle(2.0) → 12.57\nShape.Rectangle(3.0, 4.0) → 12.00\nShape.Point → 0.00\n",
    );
}
#[test]
fn struct_copy_methods_and_order() {
    let src = r#"struct Point:
    var x: int
    var y: int = 2
    func norm2() = self.x*self.x + self.y*self.y
    mut func shift(dx: int = 1):
        self.x += dx

struct Pair:
    var a: Point
    var b: Point

func shiftCopy(p: Point) -> Point:
    var q = p
    q.shift()
    return q

func main():
    var p = Point(y=int(input()), x=int(input()))
    let old = Pair(p,p)
    var copy = old
    copy.a.shift(3)
    copy.b.y++
    print(old.a.norm2(),copy.a.x,copy.b.y,old==copy)
    print(shiftCopy(p).x,p.x,Point(5).y)
    print([Point(i).norm2() for i in range(3)])"#;
    let o = flow_input(src, "run", "3\n4\n");
    assert!(o.status.success(), "{o:?}");
    assert_eq!(o.stdout, b"25 7 4 false\n5 4 2\n[4, 5, 8]\n");
}
#[test]
fn enum_variants_and_scopes() {
    expect(
        r#"enum State:
    Start
    Run
    Stop

const initial = State.Start

struct Machine:
    var state: State = State.Run

enum Result:
    Value(n: int)
    Error(text: str)
    Other(n: int)
    Empty

func main():
    let m = Machine()
    print(m.state != initial)
    match initial:
        case State.Start, State.Run:
            print("active")
        case State.Stop:
            pass
    let x = 42
    for result in [Result.Value(5), Result.Error(text="ok"), Result.Empty, Result.Other(5)]:
        let value = match result:
            case Result.Value(x) => x
            case Result.Error(s) => len(s)
            case Result.Other(_) => -2
            case _ => -1
        print(value,x)
    print(Result.Other(5)==Result.Value(5))"#,
        "true\nactive\n5 42\n2 42\n-1 42\n-2 42\nfalse\n",
    );
}
#[test]
fn record_diagnostics() {
    for src in [
        "struct Bad:\n    var x: int\n    var x: int",
        "struct Bad:\n    var x: Missing",
        "struct P:\n    var x: int\nlet p=P(1)\np.x=2",
        "struct P:\n    let x: int\nvar p=P(1)\np.x++",
        "struct P:\n    var x: int\n    func change():\n        self.x++",
        "struct P:\n    var x: int\n    mut func change():\n        self.x++\nlet p=P(1)\np.change()",
        "struct P:\n    var x: int\nprint(P())",
        "struct P:\n    var x: int\nprint(P(y=1))",
        "struct P:\n    var x: int\nprint(P(true))",
        "struct P:\n    var x: int\nprint(P(1).y)",
        "enum E:\n    A(n: int)\nvar x: int\nmatch E.A(2):\n    case E.A(x):\n        pass\nprint(x)",
        "enum Bad:\n    A\n    A",
        "enum E:\n    A(n: int)\nprint(E.A)",
        "enum E:\n    A\nprint(E.B)",
        "enum E:\n    A(n: int)\nmatch E.A(2):\n    case E.A(x):\n        pass\nprint(x)",
        "enum E:\n    A(n: int)\nmatch E.A(2):\n    case E.A:\n        pass",
        "enum E:\n    A\n    B\nmatch E.A:\n    case E.A:\n        pass\n    case E.A:\n        pass"
    ]{
        assert!(!flow(src,"check").status.success(),"{src}");
    }
    let o = flow(
        "enum E:\n    A\n    B\n    C\nlet x = match E.A:\n    case E.A => 0",
        "check",
    );
    assert!(String::from_utf8_lossy(&o.stderr).contains("E.B, E.C"));
}

#[test]
fn studio_examples_including_project_files() {
    fn check_tree(dir: &std::path::Path) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                check_tree(&path);
            } else if path.extension().is_some_and(|ext| ext == "cel") {
                let output = Command::new(env!("CARGO_BIN_EXE_celer"))
                    .arg("check")
                    .arg(&path)
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{}: {}",
                    path.display(),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }

    check_tree(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Studio/examples"));
    for (file, want) in [
        ("src/geometry", "Distance: 5.00 km\n"),
        (
            "src/main",
            "Точка 1 • 5.00 km\nТочка 2 • 10.00 km\nТочка 3 • 15.00 km\nМаршрут готов!\n",
        ),
        ("math", "Area: 78.54\n"),
        ("imports", "10.0\n"),
        ("wildcard", "5.0\n"),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_celer"))
            .args(["run", &format!("Studio/examples/{file}.cel")])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout), want);
    }
}

#[test]
fn module_graph() {
    let root = std::env::temp_dir().join(format!("celer-modules-{}", std::process::id()));
    fs::create_dir_all(root.join("src/pkg")).unwrap();
    let dir = root.join("src");
    let run = |code: &str, cmd: &str| {
        fs::write(dir.join("main.cel"), code).unwrap();
        Command::new(env!("CARGO_BIN_EXE_celer"))
            .current_dir(&dir)
            .args([cmd, "main.cel"])
            .output()
            .unwrap()
    };
    fs::write(dir.join("a.cel"),"print(42)\nprivate const K=2\ninternal func hidden() -> int = K\npublic func f(x: int) -> int = x*K\nstruct P:\n    var x: int\nenum E:\n    A").unwrap();
    fs::write(
        dir.join("pkg/b.cel"),
        "from ..a import f as twice\nfunc f(x: int) -> int = twice(x)+1\nstruct P:\n    var x: int",
    )
    .unwrap();
    let out=run("from a import *\nfrom pkg.b import *\nfrom a import f\nimport pkg.b as b\nimport a\nlet p: b.P=b.P(3)\nprint(f(p.x), b.f(3), a.P(2))\nmatch a.E.A:\n    case a.E.A:\n        print(1)","run");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, b"42\n6 7 P(x: 2)\n1\n");
    for code in [
        "from a import hidden",
        "from a import K",
        "import a\nprint(a.K)",
        "from a import *\nfrom pkg.b import *\nprint(f(1))",
        "import missing",
        "import a\nprint(f(2))",
        "import a\nimport pkg.b as b\nlet p: a.P=b.P(0)",
    ] {
        assert!(!run(code, "check").status.success(), "{code}");
    }
    let out = run(
        "from a import f\nfrom pkg.b import *\nlet n=f(2)\nprint(missing)",
        "analyze",
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("3\tn\ti64"));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("4:"));
    fs::write(dir.join("a.cel"), "import pkg.b").unwrap();
    let cycle = run("import a", "check");
    assert!(String::from_utf8_lossy(&cycle.stderr).contains("main.cel → a.cel → pkg/b.cel → a.cel"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn detailed_errors() {
    for (source, code, fragment) in [
        (
            "let count=5\nprint(coutn)",
            "E0101",
            "@detail\t6\t11\tcount\t",
        ),
        ("prnit(1)", "E0102", "@detail\t0\t5\tprint\t"),
        ("let x: flot = 1", "E0103", "\tfloat\t"),
        (
            "struct A:\n    var score: int\nprint(A(1).socre)",
            "E0104",
            "\tscore\t",
        ),
        ("var a: int = \"test\"", "E0203", "@detail\t13\t19"),
        ("func f(n: int) -> int = n\nf(true)", "E0204", "f(n: i64)"),
        ("if true\n    pass", "E0302", "@detail\t7\t7\t:\t"),
        ("import missing_test_module", "E0401", "Проверьте путь"),
    ] {
        let o = flow(source, "analyze");
        let message = String::from_utf8_lossy(&o.stderr);
        assert!(
            !o.status.success() && message.contains(code) && message.contains(fragment),
            "{source}: {message}"
        );
    }
    let err = flow("let цена=42\nprint(ценаа)", "check");
    let message = String::from_utf8_lossy(&err.stderr);
    assert!(
        message.contains(":2:7: E0101") && message.contains("^~~~~") && message.contains("цена?"),
        "{message}"
    );
    let err = flow("let cat=1\nlet car=2\nprint(cap)", "check");
    assert!(!String::from_utf8_lossy(&err.stderr).contains("Возможно"));
}
#[test]
fn dense_and_sparse_dictionary() {
    expect(r#"var d: dict[int, int] = {}
for i in range(5):
    d[i]=i
var alias=d
alias[1]=8
d.remove(4)
print(alias)
alias.remove(2)
d[1000000000]=3
alias[-1]=5
print(d)
alias.clear()
d[0]=4
d[1]=5
var sparse: dict[int, int]={1: 5, 0: 4}
print(d==sparse, sparse==d, d is alias)
print(0 in d, -1 in d, d[1])
var flags: dict[int, bool]={0: true, 1: false}
flags[5]=true
print(flags)"#,"{0: 0, 1: 8, 2: 2, 3: 3}\n{0: 0, 1: 8, 3: 3, 1000000000: 3, -1: 5}\ntrue true true\ntrue false 5\n{0: true, 1: false, 5: true}\n");
    for code in [
        "var d: dict[int, int]={0: 1}\nprint(d[-1])",
        "var d: dict[int, int]={0: 1}\nd.remove(1)",
    ] {
        assert!(String::from_utf8_lossy(&flow(code, "run").stderr).contains("KeyError"));
    }
}
#[test]
fn scalar_index_edges() {
    expect(
        "let s=\"🚀яa中\"\nprint(s[0],s[-4],s[2],s[-1],s[-3],s[3])",
        "🚀 🚀 a 中 я 中\n",
    );
    for i in ["-5", "4", "-9223372036854775808"] {
        let o = flow(&format!("let s=\"🚀яa中\"\nprint(s[{i}])"), "run");
        assert!(
            String::from_utf8_lossy(&o.stderr).contains("Индекс за пределами"),
            "{i}"
        );
    }
}

#[test]
fn canvas_symbols() {
    let out=flow("import canvas as c\nfrom canvas import circle as dot\nc.window(\"Test\")\nfor i in range(10):\n    dot(i, 25, 10, color=c.rgb(255,0,0))","analyze");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let output = String::from_utf8_lossy(&out.stdout);
    assert!(
        output.contains("@signature\tc.window\twindow(title: str")
            && output.contains("@signature\tdot\tcircle(")
    );
    for code in [
        "from canvas import missing",
        "import canvas as c\nvar t=c.Texture(\"x\")\nt.width=1",
        "import canvas as c\nlet b=c.Button(\"b\",0,0)\nb.onClick(missing)",
        "import canvas as c\nvar t=c.Text(\"x\",1,2)\nt.text=42",
        "import canvas as c\nvar t=c.Text(\"x\",1,2)\nc.image(t,0,0)",
        "import canvas as c\nc.circle(1,2)",
        "from canvas import window\nwindow(45)",
        "import canvas as c\nc.rect(1,2,3,4,unknown=5)",
    ] {
        assert!(!flow(code, "check").status.success(), "{code}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn canvas_build() {
    let root = std::env::temp_dir().join(format!("canvas-test-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    for file in [
        "poster", "counter", "orbit", "stage3d", "motion", "prism", "sound", "hello",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("Studio/examples/{file}.cel"));
        let out = Command::new(env!("CARGO_BIN_EXE_celer"))
            .current_dir(&root)
            .arg("build")
            .arg(path)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let binary = root.join("build").join(file);
        let libs = Command::new("otool")
            .arg("-L")
            .arg(&binary)
            .output()
            .unwrap();
        assert!(libs.status.success());
        assert_eq!(
            String::from_utf8_lossy(&libs.stdout).contains("Metal.framework"),
            file != "hello"
        );
        if file != "hello" && std::env::var_os("CELER_TEST_GUI").is_some() {
            assert!(Command::new(binary)
                .env("CELER_CANVAS_FRAMES", "8")
                .env(
                    "CELER_ASSETS",
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Studio/examples")
                )
                .status()
                .unwrap()
                .success());
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn io_stream_cursor_aliases_and_paths() {
    expect(r#"import std.fs as fs
import std.path as p
let base = fs.temp_dir()
let dir = p.join(base,"nested","Привет")
fs.mkdir(dir)
let file = p.join(dir,"name.txt")
let out = fs.open(file,"w",3)
out.write("a\r\n\n")
out.write_line("🚀")
out.write("tail")
print(out.tell())
out.flush()
print(fs.size(file),fs.modified(file) > 0)
out.close()
let r = fs.open(file,buffer_size=2)
let alias = r
print(r.has_next(),r.has_next(),r.tell(),r.read_line(),r.tell())
print(len(r.read_line()),r.read_line(),r.tell(),r.read())
print(r.has_next())
r.seek(0)
print(r.read_bytes(3), r.tell())
alias.close()
print(r.closed())
print(p.stem(file),p.extension(file),p.name(p.with_extension(file,"log")))
let moved = p.join(dir,"new")
fs.move(file,moved)
print(fs.exists(file),fs.is_file(moved),fs.is_dir(dir),p.relative(moved,dir))
print(p.is_absolute(p.absolute(".")),p.normalize("a/b/../c"))
fs.remove(moved)
fs.rmdir(dir)
fs.rmdir(p.parent(dir))
fs.rmdir(base)"#,"13\n13 true\ntrue true 0 a 3\n0 🚀 9 tail\nfalse\n[97, 13, 10] 3\ntrue\nname .txt name.log\nfalse true true new\ntrue a/c\n");
}

#[test]
fn io_binary_and_text_roundtrip() {
    expect(
        r#"from std.fs import *
import std.path as p
let dir=temp_dir()
let file=p.join(dir,"bytes")
write_bytes(file,[0,255])
let f=open(file,"ab",1)
f.write_bytes([1,2])
f.close()
let data=read_bytes(file)
print(data)
let r=open(file,"rb",3)
print(r.read_bytes(1),r.read_bytes(2),r.read_bytes(50),r.has_next())
r.close()
write_lines(file,["", "яблоко", "end"])
print(read_lines(file))
write_text(file,"")
append(file,"🎵")
print(read_text(file))
remove(file)
rmdir(dir)"#,
        "[0, 255, 1, 2]\n[0] [255, 1] [2] false\n[, яблоко, end]\n🎵\n",
    );
}

#[test]
fn io_document_roundtrips() {
    expect(
        r#"import std.json as json
import std.toml as toml
import std.csv as csv
import std.fs as fs
import std.path as path
let folder=fs.temp_dir()
let p=path.join(folder,"config")
let obj=json.object()
let a=json.array()
a.push("hello")
a.push(42)
a.push(true)
a.push(3.5)
a.push(json.parse("null"))
obj.set("items",a)
json.write(p,obj)
let doc=json.read(p)
let items=doc.get("items")
print(doc.keys(),items.size(),items.at(0).as_str(),items.at(-1).kind())
print(items.at(1).as_int(),items.at(2).as_bool(),items.at(3).as_float())
let cfg=toml.parse("[app]\nport = 80\nrelease = 2025-03-02\n")
let app=cfg.get("app")
app.set("port", 8080)
app.set("debug",false)
cfg.set("app",app)
toml.write(p,cfg)
let restored=toml.read(p).get("app")
print(restored.get("port").as_int(),restored.get("debug").as_bool(),restored.get("release").kind())
let rows=[["x;y", "a\"b", ""], ["a\nb", "в", "z"]]
csv.write(p,rows,";")
print(csv.read(p,";")==rows)
print(csv.parse("one,two,\r\n")[0])
fs.remove(p)
fs.rmdir(folder)"#,
        "[items] 5 hello null\n42 true 3.5\n8080 false date\ntrue\n[one, two, ]\n",
    );
}

#[test]
fn io_errors_and_hints() {
    for (source, expected) in [
        (
            "import std.fs as fs\nfs.write_bytes(\"bad\",[256])",
            "0..255",
        ),
        (
            "import std.fs as fs\nlet f=fs.open(\".\")\nf.close()\nprint(f.read())",
            "Closed file",
        ),
        ("import std.json as j\nprint(j.parse(\"[\"))", "parse_error"),
        ("import std.toml as t\nprint(t.parse(\"a =\"))", "TOML"),
        ("import std.csv as c\nprint(c.parse(\"a,\\\"b\"))", "CSV"),
    ] {
        let output = flow(source, "run");
        let err = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success() && err.contains(expected), "{err}");
    }
    for source in [
        "import std.fs as fs\nfs.write(\"x\",45)",
        "import std.fs as fs\nlet f=fs.open(\"foo\")\nf.write(5)",
        "import std.json as j\nimport std.toml as t\nj.write(\"x\",t.object())",
    ] {
        assert!(!flow(source, "check").status.success(), "{source}");
    }
    let out = flow(
        "import std.fs as fs\nlet f=fs.open(\"does-not-exist\")",
        "analyze",
    );
    let hints = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success()
            && hints.contains("@method\tFile.read_line() str")
            && hints.contains("@signature\tfs.open\t")
            && hints.contains("2\tf\tFile")
    );
}

#[test]
fn optimized_sequences() {
    expect(
        r#"var s = "a🙂b界"
for i in range(2):
    s += s
print(s[1:4],s[-4:-1],s[-99:1],len(s[5:2]),len(s[:]))
var d: dict[int,str] = {}
for i in range(4):
    d[i] = s
let alias = d
d.remove(1)
d[8] = "eight"
print(len(alias),alias[8],alias[2]==s)
let a = [true,false,true]
print(a[1:],a[2:1],a[::-1])"#,
        "🙂b界 a🙂b a 0 16\n4 eight true\n[false, true] [] [true, false, true]\n",
    );
}

#[test]
fn independent_document_snapshots() {
    for format in ["json", "toml"] {
        expect(
            &format!(
                r#"import std.{format} as doc
let root=doc.object()
let data=doc.array()
data.push(1)
root.set("a",data)
let child=root.get("a")
let alias=child
let sibling=root.get("a")
child.push(2)
root.set("a",42)
print(alias.size(),sibling.size(),root.get("a").as_int())
let first=child.at(0)
child.push(child)
print(first.as_int(),child.size(),child.at(-1).size())
root.set("self",root)
print(root.get("self").get("a").as_int())"#
            ),
            "2 1 42\n1 3 2\n42\n",
        );
    }
}

#[test]
fn shorthand_repeat_and_percent() {
    expect(
        include_str!("../../Studio/examples/pairs.cel"),
        "7 42\n42 7\n",
    );
    expect(include_str!("../../Studio/examples/rounds.cel"),"Round 1 (even) • 40.0 damage\nRound 2 (odd) • 35.0 damage\nRound 3 (even) • 30.0 damage\nReady!\nReady!\n130\n");
    expect(
        r#"count := 4
sum := 0
repeat count as i:
    count = 0
    if i == 1:
        continue
    sum += i
repeat -1:
    sum += 99
repeat 0:
    sum += 99
print(sum, 100 * 12.5%, 7%2, 7%-2, 100 * 25%)"#,
        "5 12.5 1 -1 25.0\n",
    );
}

#[test]
fn parallel_assignment_and_branch_order() {
    expect(
        r#"func seen(i: int) -> int:
    print(i)
    return i
func pair() = 12, "hello"
x, y := 1, 2
x, y = seen(y), seen(x)
print(x, y)
x, y = [4, 5]
let a, b = pair()
print(x, y, a, b)
print(seen(3) if false else seen(4))
repeat 2 as i:
    x, y = y, x
    print(x, y)"#,
        "2\n1\n2 1\n4 5 12 hello\n4\n4\n5 4\n4 5\n",
    );
}

#[test]
fn reject_bad_shortcuts() {
    for src in [
        "x := 1\nx := 2",
        "x := 1\nx = true",
        "let x = 0\ny := 2\nx,y = y,x",
        "x,x := 1,2",
        "x,y := 1,2,3",
        "x,y := 1,2\nx,y = 1,true",
        "x,y := 1,2\nx,x = 1,2",
        "repeat 2.5:\n    pass",
        "repeat 1 as i:\n    i = 4",
        "repeat 2 as i:\n    pass\nprint(i)",
        "assert 1",
        "test \"a\":\n    pass\ntest \"a\":\n    pass",
        "func f():\n    test \"bad\":\n        pass",
    ] {
        assert!(!flow(src, "check").status.success(), "{src}");
    }
}

#[test]
fn test_cases_are_isolated_and_stripped() {
    let src = r#"counter := 0
test "fails":
    counter += 1
    assert false
test "fresh":
    assert counter == 0
    print("independent")"#;
    expect(src, "");
    let o = flow(src, "test");
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(
        !o.status.success()
            && out.contains("FAIL fails")
            && out.contains("PASS fresh")
            && out.contains("1 passed, 1 failed"),
        "{out}"
    );
    assert!(String::from_utf8_lossy(&o.stderr).contains(":4:1: E0501"));
    let src = include_str!("../../Studio/examples/testing.cel");
    expect(src, "Score: 6\n");
    let o = flow(src, "test");
    assert!(o.status.success());
    assert_eq!(
        String::from_utf8_lossy(&o.stdout),
        "PASS No hits\nPASS Three hits\n2 passed, 0 failed\n"
    );
}

#[test]
fn discover_and_filter_tests_with_imports() {
    let root = std::env::temp_dir().join(format!("celer-discovery-{}", std::process::id()));
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/math.cel"), "left, right := 1, 3\n").unwrap();
    fs::write(root.join("src/tests.cel"),"from .math import left, right\ntest \"import\":\n    assert left + right == 4\ntest \"other\":\n    assert true").unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_celer"))
            .current_dir(&root)
            .arg("test")
            .args(args)
            .output()
            .unwrap()
    };
    fs::write(
        root.join("src/comment.cel"),
        "/*\ntest \"inside a comment\":\n*/\n",
    )
    .unwrap();
    let all = run(&[]);
    assert!(
        all.status.success(),
        "{}",
        String::from_utf8_lossy(&all.stderr)
    );
    assert!(String::from_utf8_lossy(&all.stdout).contains("2 passed"));
    let one = run(&["src/tests.cel", "--line", "2"]);
    fs::write(
        root.join("src/helper.cel"),
        "func verify():\n    assert false",
    )
    .unwrap();
    fs::write(
        root.join("src/imported.cel"),
        "from .helper import verify\ntest \"broken\":\n    verify()",
    )
    .unwrap();
    let broken = run(&["src/imported.cel"]);
    assert!(
        String::from_utf8_lossy(&broken.stderr).contains("helper.cel:2:1: E0501"),
        "{}",
        String::from_utf8_lossy(&broken.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&one.stdout),
        "PASS import\n1 passed, 0 failed\n"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn optional_access_and_lazy_defaults() {
    expect(
        include_str!("../../Studio/examples/nullable.cel"),
        "Guest\nCELER\n24\n3.14\nMissing\n",
    );
    expect(
        r#"
func fallback() -> int:
    print("called")
    return 12
var n: int? = 0
n ??= fallback()
print(n ?? fallback())
n = null
n ??= fallback()
print(n)
let table = {"a": 4}
print(table?["a"],table?["b"])
let s = "🦀a"
print(s?[-2],s?[2])
let xs: list[int]? = null
print(xs?[fallback()])
print(int.parse("9223372036854775808"), float.parse("nan"))
"#,
        "0\ncalled\n12\n4 null\n🦀 null\nnull\nnull null\n",
    );
}
#[test]
fn narrowing_expires() {
    for src in [
        "var x: str? = null\nprint(x.upper())",
        "var x: str? = \"a\"\nif x != null:\n    x = null\n    print(x.upper())",
        "var x: str? = \"a\"\nfunc clear():\n    x = null\nif x != null:\n    clear()\n    print(x.upper())",
    ]{
        let o=flow(src,"analyze");
        let err=String::from_utf8_lossy(&o.stderr);
        assert!(!o.status.success()&&err.contains("E0205")&&err.contains("\t?.\t"),"{err}");
    }
    expect(
        "let x: str? = \"yes\"\nif x == null:\n    pass\nelse:\n    print(x.upper())",
        "YES\n",
    );
}
#[test]
fn fallible_results_and_files() {
    expect(
        include_str!("../../Studio/examples/results.cel"),
        "Ok(25.0)\nErr(Zero denominator)\n42\n0\n",
    );
    expect(
        include_str!("../../Studio/examples/recovery.cel"),
        "true\nFirst note\nNo more notes\n",
    );
}
#[test]
fn cleanup_order_and_trace() {
    expect(
        r#"
func work() -> int:
    defer print("outer")
    try:
        defer print("inner")
        raise ValueError("invalid")
    except ValueError as e:
        print(e.kind, e.message)
        return 7
    finally:
        print("end")
print(work())
"#,
        "inner\nValueError invalid\nend\nouter\n7\n",
    );
    let o = flow(
        "func inner():\n    raise ValueError(\"bad\")\nfunc outer():\n    inner()\nouter()",
        "run",
    );
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(
        !o.status.success() && e.contains("at inner") && e.contains("at outer"),
        "{e}"
    );
}
#[test]
fn optional_guards_and_inline_parse() {
    expect("print(int.parse(\"3\") ?? 0)", "3\n");
    expect(
        r#"
func length(x: str?) -> int:
    if x == null:
        return 0
    return len(x)
var x: str? = "string"
print(length(x))
while x != null:
    print(x.lower())
    x = null
print(length(x))
"#,
        "6\nstring\n0\n",
    );
}

#[test]
fn expressive_examples() {
    expect(
        include_str!("../../Studio/examples/pipeline.cel"),
        "120\n[6, 5, 4, 3, 2, 1] 3.5 3\n[6, 5, 4, 3, 2, 1]\n",
    );
    expect(
        include_str!("../../Studio/examples/words.cel"),
        "Привіт\n[one, 2, three]\nCELERCELER\n",
    );
    expect(
        r#"
let square = x => x * x
print(square(5), square(2.5))
let xs = [3,1,2]
xs.insert(0,2)
xs.sort()
print(xs, xs.unique(), xs.zip([5,6]))
print(xs.any(x => x == 1), xs.all(x => x > 0), xs.count(x => x == 2))
print(xs.first(), xs.last(), xs.min(), xs.max())
func valid(x: str?) -> bool:
    if x == null or x.len() < 2:
        return false
    return x.starts_with("a")
print(valid(null), valid("ab"))
"#,
        "25 6.25\n[1, 2, 2, 3] [1, 2, 3] [(1, 5), (2, 6)]\ntrue true 2\n1 3 1 3\nfalse true\n",
    );
}
#[test]
fn studio_multiple_errors() {
    let out = flow("print(missing)\nprint(unknown)", "analyze");
    let e = String::from_utf8_lossy(&out.stderr);
    assert!(
        e.contains("@issue\t2:") && e.contains("missing") && e.contains("unknown"),
        "{e}"
    );
}
#[test]
fn native_vectors_matrices_and_units() {
    expect(r##"unit hp
unit coin
unit gem = 100coin
type Percentage = int[0..=100]
var hp_left = 100hp
hp_left -= 10hp
print(hp_left, (2gem + 50coin).to(coin), 10m + 5cm, 100km / 2h)
print(1000ms.to(s), 2s * 3Hz, 2m > 100cm)
var pct: Percentage = 99
pct += 1
print(pct, pct < 101)
var v = vec3(1,2,3)
v.x += 3
print(v.xy, v.zyx, ivec2(2,3) * 2)
let q = quat.euler(0deg,90deg,0deg)
let m = mat4.rotate_y(90deg)
print(approximately(m.determinant(),1), q.rotate(v).distance_to(m.transform(v)) < 0.000001)
print(vec2.ZERO.normalized(), vec3.RIGHT.cross(vec3.UP))
print(Rect(0,0,10,10).contains(vec2(1,2)), Sphere(vec3.ZERO, 1).contains(vec3.UP))
var tint = color("#804020")
tint.a = 0.5
print(tint.to_hex(), hsl(120, 1, 0.5), rgba(255,0,0,1))"##,
"90 hp 250 coin 10.05 m 50 km/h\n1 s 6.0 true\n100 true\nvec2(4.0, 2.0) vec3(3.0, 2.0, 4.0) ivec2(4, 6)\ntrue true\nvec2(0.0, 0.0) vec3(0.0, 0.0, 1.0)\ntrue true\n#80402080 #00FF00 #FF0000\n");
}
#[test]
fn reject_invalid_native_math() {
    for s in [
        "print(4kg + 2s)",
        "unit hp\nunit gold\nvar n = 2hp\nn -= 1gold",
        "print(2cm.to(kg))",
        "print(vec2.ZERO.z)",
        "print(vec2(1,2)+vec3.ZERO)",
        "print(mat3.identity()*vec2.ONE)",
        "type Limit = int[0..=10]\nvar n: Limit = 11",
        "type Interval = float[1..=0]",
        "print(mat4.rotate_y(3kg))",
    ] {
        assert!(!flow(s, "check").status.success(), "{s}");
    }
}
#[test]
fn dynamic_math_guards() {
    for s in [
        "type Limit = int[0..=10]\nvar n: Limit = 9\nn += 2\nprint(n)",
        "print(2km / 0s)",
        "print(mat3.scale(vec2.ZERO).inverse())",
        "print(color(\"#qqqqqq\"))",
    ] {
        let out = flow(s, "run");
        assert!(
            !out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Celer:"),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
#[test]
fn native_vector_buffers() {
    expect(
        "let data = [vec2(i, i) for i in range(32)]\nprint(data[3].dot(data[4]))",
        "24.0\n",
    );
}
