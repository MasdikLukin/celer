mod collections;
pub(crate) mod modules;
use collections::Source;
mod express;
mod native;
mod records;
mod safety;
use records::Record;
mod functions;
mod strings;
use crate::value::{Type, Value};
use functions::{Function, Output};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
#[derive(Debug)]
pub struct Program {
    pub tests: Vec<(usize, String)>,
    pub prints: Vec<Print>,
    pub native: Option<String>,
    pub globals: String,
    pub warnings: Vec<String>,
    pub calls: Vec<(usize, usize, usize)>,
}
fn reserved(name: &str) -> bool {
    matches!(
        name,
        "true"
            | "try"
            | "except"
            | "finally"
            | "raise"
            | "with"
            | "defer"
            | "None"
            | "Some"
            | "Ok"
            | "Err"
            | "false"
            | "from"
            | "import"
            | "private"
            | "internal"
            | "public"
            | "as"
            | "struct"
            | "enum"
            | "mut"
            | "operator"
            | "func"
            | "return"
            | "void"
            | "null"
            | "div"
            | "input"
            | "len"
            | "is"
            | "array"
            | "list"
            | "dict"
            | "set"
            | "tuple"
            | "any"
            | "print"
            | "var"
            | "let"
            | "const"
            | "match"
            | "case"
            | "if"
            | "elif"
            | "else"
            | "for"
            | "in"
            | "range"
            | "while"
            | "do"
            | "loop"
            | "repeat"
            | "test"
            | "assert"
            | "pass"
            | "break"
            | "continue"
            | "not"
            | "and"
            | "or"
    ) || Type::named(name).is_some()
}
#[derive(Clone)]
struct Binding {
    depth: u32,
    slot: String,
    ty: Type,
    value: Option<Value>,
    mutable: bool,
}
use std::iter::Peekable;
use std::str::Chars;

// A post-test runs on continue as well. Hoist its direct locals and
// intersect the sets of initialized slots at every path to the test.
struct PostTest {
    depth: u32,
    declarations: String,
    continued: Option<HashSet<String>>,
}
struct Growth {
    begin: usize,
    end: usize,
    target: String,
    key: Option<String>,
}
const BLOCK_OPEN: &str = "{\n";
const BLOCK_CLOSE: &str = "}\n";
struct Parser<'a> {
    tests: Vec<(usize, String)>,
    test_code: String,
    testing: bool,
    has_shorthand: bool,
    functions: Vec<Function>,
    overloads: HashMap<String, Vec<usize>>,
    definitions: HashMap<usize, usize>,
    records: HashMap<String, Record>,
    current: Option<usize>,
    entry: Option<usize>,
    globals: String,
    defs: String,
    warnings: Vec<String>,
    exits: bool,
    calls: Vec<(usize, usize, usize)>,
    chars: Peekable<Chars<'a>>,
    env: HashMap<String, Binding>,
    report: &'a dyn Fn(usize, &str, Type),
    modules: Option<&'a modules::Modules>,
    line: usize,
    column: usize,
    cpp: String,
    prints: Vec<Print>,
    dynamic: bool,
    expected: Option<Type>,
    last_growth: Option<Growth>,
    indent: Option<usize>,
    loops: Vec<Option<PostTest>>,
    lazy: usize,
    lambdas: HashMap<String, express::Lambda<'a>>,
    narrow: HashSet<String>,
    cleanup: bool,
}

#[derive(Debug, PartialEq)]
pub struct Print(pub String);

impl Parser<'_> {
    fn next(&mut self) -> Option<char> {
        let c = self.chars.next()?;
        if c == '\n' {
            self.line += 1;
            self.column = 1
        } else {
            self.column += 1
        }
        Some(c)
    }
    fn eat(&mut self, c: char) -> bool {
        if self.chars.peek() == Some(&c) {
            self.next();
            true
        } else {
            false
        }
    }
    fn error(&self, msg: &str) -> String {
        self.error_at(msg, self.column)
    }
    fn error_at(&self, msg: &str, column: usize) -> String {
        let mut out = format!("{}:{}: E0001 · {}", self.line, column, msg);
        use crate::diagnostics::suggestion;
        let candidate = if let Some(word) = msg.strip_prefix("Неизвестное имя ") {
            suggestion(word, self.env.keys().map(String::as_str))
        } else if let Some(word) = msg.strip_prefix("Неизвестный тип ") {
            suggestion(
                word,
                self.records.keys().map(String::as_str).chain([
                    "int", "float", "bool", "str", "char", "uint", "list", "dict", "set", "tuple",
                    "array",
                ]),
            )
        } else if let Some(word) = msg.strip_prefix("Неизвестная функция ") {
            suggestion(
                word,
                self.overloads
                    .keys()
                    .map(String::as_str)
                    .chain(["print", "input", "len", "int", "float", "str"]),
            )
        } else {
            None
        };
        if let Some(word) = candidate {
            write!(out, "\n@replace\t{word}").unwrap()
        }
        out
    }
    fn space(&mut self) {
        while self.eat(' ') || self.eat('\t') || self.eat('\r') {}
    }
    fn peek(&mut self) -> char {
        self.chars.peek().copied().unwrap_or('\n')
    }
    fn token(&mut self, s: &str) -> bool {
        let mut iter = self.chars.clone();
        if !s.chars().all(|c| iter.next() == Some(c)) {
            return false;
        }
        if s.starts_with(char::is_alphabetic) && iter.peek().copied().is_some_and(ident_char) {
            return false;
        }
        debug_assert!(!s.contains('\n'));
        self.chars = iter;
        self.column += s.chars().count();
        true
    }
    fn expect(&mut self, c: char) -> Result<(), String> {
        self.space();
        if self.eat(c) {
            Ok(())
        } else {
            Err(self.error(&format!("Ожидается {c}")))
        }
    }
    fn name(&mut self) -> Result<String, String> {
        self.space();
        let mut s = String::new();
        if !(self.peek().is_alphabetic() || self.peek() == '_') {
            return Err(self.error("Ожидается имя"));
        }
        while ident_char(self.peek()) {
            s.push(self.next().unwrap())
        }
        Ok(s)
    }
    fn number(&mut self, negative: bool) -> Result<Value, String> {
        let mut s = if negative {
            String::from("-")
        } else {
            String::new()
        };
        let hex = self.chars.clone().take(2).eq("0x".chars());
        while self.peek().is_ascii_alphanumeric()
            || matches!(self.peek(), '_' | '.')
            || (!hex && s.ends_with(['e', 'E']) && matches!(self.peek(), '+' | '-'))
        {
            if self.peek() == '.'
                && self.chars.clone().nth(1).is_some_and(|c| c.is_alphabetic())
                && crate::math::literal(&s).is_some()
            {
                break;
            }
            if self.chars.clone().take(2).eq("..".chars()) {
                break;
            }
            s.push(self.next().unwrap());
        }
        let mut value = crate::math::literal(&s)
            .unwrap_or_else(|| Value::number(&s))
            .map_err(|e| self.error(&e))?;
        // Preserve modulo whenever the next token can start a divisor (including -x).
        if self.peek() == '%' {
            let mut rest = self
                .chars
                .clone()
                .skip(1)
                .skip_while(|c| matches!(c, ' ' | '\t' | '\r'))
                .peekable();
            let suffix = match rest.peek().copied() {
                None
                | Some('\n' | ',' | ')' | ']' | '}' | ':' | '*' | '/' | '<' | '>' | '=' | '!') => {
                    true
                }
                Some(ch) if ch.is_alphabetic() => matches!(
                    rest.take_while(|c| ident_char(*c))
                        .collect::<String>()
                        .as_str(),
                    "if" | "else" | "and" | "or"
                ),
                _ => false,
            };
            if suffix {
                self.next();
                value = value
                    .binary("/", &Value::number("100")?)
                    .map_err(|e| self.error(&e))?;
                value.percent = true;
            }
        }
        Ok(value)
    }
    fn atom(&mut self, depth: u32) -> Result<Value, String> {
        self.space();
        let want = self.expected.take();
        let expected = want.and_then(|t| t.optional().unwrap_or(t).group());
        match self.peek() {
            '[' | '{' => self.literal(depth, expected),
            '(' => self.parens(depth, expected),

            '"' => self.string(depth, false),
            'r' if self.chars.clone().nth(1) == Some('"') => {
                self.next();
                self.string(depth, true)
            }
            '\'' => {
                self.next();
                let c = match self.next() {
                    Some('\\') => match self.next() {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('r') => '\r',
                        Some(c @ ('\\' | '\'')) => c,
                        _ => return Err(self.error("Некорректный символ")),
                    },
                    Some(c) if !matches!(c, '\n' | '\r' | '\0' | '\'') => c,
                    _ => return Err(self.error("Ожидается один символ")),
                };
                if !self.eat('\'') {
                    return Err(self.error("Ожидается один символ в одинарных кавычках"));
                }
                Ok(Value::text(c.to_string(), Type::Char))
            }
            '+' | '-' => {
                let neg = self.next() == Some('-');
                self.space();
                if neg && self.peek().is_ascii_digit() {
                    // Parse signed minima directly, except when exponentiation binds first.
                    let saved = (self.chars.clone(), self.column);
                    let v = self.number(true);
                    self.space();
                    if !self.chars.clone().take(2).eq("**".chars()) {
                        return v;
                    }
                    (self.chars, self.column) = saved;
                }
                self.expr(3, depth + 1)?
                    .unary(neg)
                    .map_err(|e| self.error(&e))
            }
            '0'..='9' => self.number(false),
            _ => {
                let name = self.reference()?;
                let saved = (self.chars.clone(), self.column);
                self.space();
                if let Some(v) = self.math_atom(&name, depth)? {
                    return Ok(v);
                }
                if matches!(name.as_str(), "null" | "None" | "Some" | "Ok" | "Err") {
                    return self.constructor(&name, want, depth);
                }
                if matches!(name.as_str(), "int" | "float") && self.token(".parse") {
                    self.expect('(')?;
                    let v = self.typed_expr(Some(Type::Str), depth + 1)?;
                    self.expect(')')?;
                    let t = Type::named(&name).unwrap();
                    return Ok(Value::runtime(
                        crate::value::Kind::Maybe(t).intern()?,
                        format!("cel_parse<{}>({})", t.native(), v.emit()),
                    ));
                }
                if self.records.get(&name).is_some_and(|d| d.enumeration) && self.eat('.') {
                    return self.enum_value(&name, depth);
                }
                if self.peek() == '(' {
                    if self.lambda_id(&name).is_some() {
                        self.next();
                        let x = self.expr(0, depth + 1)?;
                        self.expect(')')?;
                        return self.apply_lambda(&name, x, depth);
                    }
                    if matches!(name.as_str(), "len" | "input" | "int" | "float" | "str") {
                        return self.builtin(&name, depth);
                    }
                    // In expression position a Canvas shape creates a retained handle.
                    let mut target = name.clone();
                    if let Some((prefix, shape)) = name.split_once(':') {
                        if matches!(
                            shape,
                            "circle" | "rect" | "square" | "cube" | "line" | "text"
                        ) && self
                            .modules
                            .and_then(|m| m.canvas)
                            .is_some_and(|id| prefix == format!("#{id}"))
                        {
                            target =
                                format!("{prefix}:{}{}", shape[..1].to_uppercase(), &shape[1..]);
                        }
                    }
                    let (result, code) = self.call(&target, depth)?;
                    if let Output::Typed(ty) = result {
                        return Ok(Value::runtime(ty, code));
                    }
                    return Err(self.error("Функция void не возвращает значение"));
                }
                (self.chars, self.column) = saved;
                match name.as_str() {
                    "true" | "false" => Ok(Value::boolean(name == "true")),
                    _ => {
                        let b = self
                            .env
                            .get(&name)
                            .ok_or_else(|| self.error(&format!("Неизвестное имя {name}")))?;
                        let v = b
                            .value
                            .clone()
                            .ok_or_else(|| self.error(&format!("{name} не инициализирована")))?;
                        let value = if self.dynamic && !v.constant {
                            Value::runtime(
                                b.ty,
                                if b.depth == 0 && self.current.is_some() {
                                    format!("load_global(ready{0},{0})", b.slot)
                                } else {
                                    b.slot.clone()
                                },
                            )
                        } else {
                            v
                        };
                        if let Some(t) = b.ty.optional().filter(|_| self.narrow.contains(&b.slot)) {
                            return Ok(Value::runtime(t, format!("{}.get()", value.emit())));
                        }
                        Ok(value)
                    }
                }
            }
        }
    }
    fn boolean(&self, v: &Value) -> Result<String, String> {
        if v.ty != Type::Bool {
            return Err(self.error("Условие должно иметь тип bool"));
        }
        Ok(v.emit())
    }
    fn source(&mut self, depth: u32) -> Result<Source, String> {
        self.space();
        let (a, b, step, inclusive) = if self.token("range") {
            self.expect('(')?;
            let first = self.expr(0, depth + 1)?;
            let (a, b) = if self.eat(',') {
                (first, self.expr(0, depth + 1)?)
            } else {
                (Value::number("0")?, first)
            };
            let step = if self.eat(',') {
                self.expr(0, depth + 1)?
            } else {
                Value::number("1")?
            };
            self.expect(')')?;
            (a, b, step, false)
        } else {
            let a = self.expr(1, depth + 1)?;
            if !self.token("..") {
                if a.ty.group().is_some() || a.ty == Type::Str {
                    return Ok(Source::Items(a));
                }
                return Err(self.error("Ожидается коллекция, range или диапазон .."));
            }
            let inclusive = self.eat('=');
            (a, self.expr(1, depth + 1)?, Value::number("1")?, inclusive)
        };
        if step.code.is_none() && step.show() == "0" {
            return Err(self.error("Шаг range не может быть нулевым"));
        }
        let int = |v: Value| {
            v.cast(Type::I(64))
                .map(|x| x.emit())
                .map_err(|_| self.error("Для диапазона требуется int"))
        };
        // A unit stride reaches the exclusive bound without overflowing.
        // Inclusive MAX and all variable strides keep the widened induction.
        let narrow = step.known_i64() == Some(1)
            && (!inclusive || b.known_i64().is_some_and(|end| end < i64::MAX));
        Ok(Source::Range(
            format!(
                "Range{{{},{},{},{inclusive}}}",
                int(a)?,
                int(b)?,
                int(step)?
            ),
            narrow,
        ))
    }
    fn logic(&mut self, level: u8, depth: u32) -> Result<Value, String> {
        if depth > 96 {
            return Err(self.error("Слишком глубокая вложенность"));
        }
        self.space();
        if level == 2 && self.token("not") {
            let arg = self.logic(2, depth + 1)?;
            if let Some(v) = arg.truth() {
                return Ok(Value::boolean(!v));
            }
            return Ok(Value::runtime(
                Type::Bool,
                format!("(!{})", self.boolean(&arg)?),
            ));
        }
        if level == 3 {
            let mut left = self.expr(1, depth)?;
            let mut comparisons = 0;
            let mut chain = String::new();
            let cache = |v: &mut Value, i: usize, chain: &mut String| {
                if let Some(code) = &mut v.code {
                    write!(chain, "auto q{i}={code};").unwrap();
                    *code = format!("q{i}");
                }
            };
            let mut folded = Some(true);
            loop {
                self.space();
                let neg = self.token("not");
                self.space();
                if self.token("in") {
                    folded = None;
                    if comparisons == 0 {
                        cache(&mut left, 0, &mut chain)
                    }
                    let test = self.member_test(left.clone(), depth)?;
                    write!(
                        chain,
                        "if({}({test}))return false;",
                        if neg { "" } else { "!" }
                    )
                    .unwrap();
                    comparisons += 1;
                    self.space();
                    break;
                }
                if neg {
                    return Err(self.error("Ожидается in"));
                }
                if self.token("is") {
                    self.space();
                    let neg = self.token("not");
                    let right = self.expr(1, depth + 1)?;
                    if left.ty != right.ty
                        || !matches!(
                            left.ty.group(),
                            Some(
                                crate::value::Kind::List(_)
                                    | crate::value::Kind::Dict(..)
                                    | crate::value::Kind::Set(_)
                            )
                        )
                    {
                        return Err(self.error("is требует две однотипные ссылочные коллекции"));
                    }
                    if comparisons == 0 {
                        cache(&mut left, 0, &mut chain)
                    }
                    write!(
                        chain,
                        "if({}.ptr {} {}.ptr)return false;",
                        left.emit(),
                        if neg { "==" } else { "!=" },
                        right.emit()
                    )
                    .unwrap();
                    folded = None;
                    comparisons += 1;
                    break;
                }
                let Some(op) = ["==", "!=", "<=", ">=", "<", ">"]
                    .into_iter()
                    .find(|op| self.token(op))
                else {
                    break;
                };
                if comparisons > 0 {
                    self.lazy += 1
                }
                let mut right = self.expr(1, depth)?;
                // An absence check only reads the tag. Do not copy a string or aggregate.
                if comparisons == 0
                    && matches!(op, "==" | "!=")
                    && !matches!(self.peek(), '=' | '!' | '<' | '>' | 'i' | 'n')
                {
                    use crate::value::Kind;
                    let operand = match (left.ty.kind(), right.ty.kind()) {
                        (Some(Kind::Maybe(_)), Some(Kind::Null)) => Some(&left),
                        (Some(Kind::Null), Some(Kind::Maybe(_))) => Some(&right),
                        _ => None,
                    };
                    if let Some(v) = operand {
                        return Ok(Value::runtime(
                            Type::Bool,
                            format!("({}{}.has())", if op == "==" { "!" } else { "" }, v.emit()),
                        ));
                    }
                }
                left = crate::math::scalar(&left);
                right = crate::math::scalar(&right);
                if comparisons == 0 {
                    cache(&mut left, 0, &mut chain)
                }
                cache(&mut right, comparisons + 1, &mut chain);
                if comparisons > 0 {
                    self.lazy -= 1
                }
                let (a, b) = if let Ok(b) = right.cast(left.ty) {
                    (left, b)
                } else {
                    (
                        left.cast(right.ty).map_err(|e| self.error(&e))?,
                        right.clone(),
                    )
                };
                if crate::math::name(a.ty).is_some_and(|n| {
                    matches!(
                        n.as_str(),
                        "AABB" | "Sphere" | "Rect" | "Circle" | "Plane" | "Ray"
                    )
                }) {
                    return Err(self.error("Use a geometric predicate"));
                }
                if matches!(
                    a.ty,
                    Type::Bool | Type::Group(_) | Type::Named(_) | Type::Any
                ) && !crate::math::name(a.ty).is_some_and(|n| {
                    crate::math::unit(&n).is_some() || crate::math::range(&n).is_some()
                }) && !matches!(op, "==" | "!=")
                {
                    return Err(self.error("Для этого типа допустимы == и !="));
                }
                folded = folded.and_then(|v| if v { a.compare(op, &b) } else { Some(false) });
                write!(chain, "if(!({} {op} {}))return false;", a.emit(), b.emit()).unwrap();
                comparisons += 1;
                left = right;
            }
            if comparisons == 0 {
                return Ok(left);
            }
            if let Some(v) = folded {
                return Ok(Value::boolean(v));
            }
            return Ok(Value::runtime(
                Type::Bool,
                format!("([&](){{{chain}return true;}}())"),
            ));
        }
        let fact = if level < 2 { self.null_test() } else { None };
        let mut v = self.logic(level + 1, depth)?;
        if level == 2 {
            return Ok(v);
        }
        let (word, op) = if level == 0 {
            ("or", "||")
        } else {
            ("and", "&&")
        };
        while self.token(word) {
            let a = self.boolean(&v)?;
            self.lazy += 1;
            let added = fact
                .as_ref()
                .filter(|(s, yes)| *yes == (word == "and") && self.narrow.insert(s.clone()));
            let right = self.logic(level + 1, depth)?;
            if let Some((s, _)) = added {
                self.narrow.remove(s);
            }
            self.lazy -= 1;
            let b = self.boolean(&right)?;
            v = match (v.truth(), right.truth()) {
                (Some(x), _) if x == (word == "or") => Value::boolean(x),
                (Some(_), Some(y)) => Value::boolean(y),
                _ => Value::runtime(Type::Bool, format!("({a} {op} {b})")),
            };
        }
        Ok(v)
    }
    // Precedence climbing: exponentiation is right-associative and binds above unary minus.
    fn expr(&mut self, min: u8, depth: u32) -> Result<Value, String> {
        if depth > 96 {
            return Err(self.error("Слишком глубокая вложенность"));
        }
        if min == 0 {
            let yes = self.logic(0, depth)?;
            self.continuation();
            let yes = self.pipeline(yes)?;
            if self.token("??") {
                return self.fallback(yes, depth);
            }
            if !self.token("if") {
                return Ok(yes);
            }
            let cond = self.logic(0, depth + 1)?;
            let test = self.boolean(&cond)?;
            if !self.token("else") {
                return Err(self.error("Ожидается else"));
            }
            self.lazy += 1;
            let no = self.expr(0, depth + 1)?;
            self.lazy -= 1;
            let (yes, no) = match no.cast(yes.ty) {
                Ok(other) => (yes, other),
                Err(e) => (yes.cast(no.ty).map_err(|_| self.error(&e))?, no),
            };
            if let Some(test) = cond.truth() {
                return Ok(if test { yes } else { no });
            }
            return Ok(Value::runtime(
                yes.ty,
                format!("({test}?{}:{})", yes.emit(), no.emit()),
            ));
        }
        let mut lhs = self.atom(depth)?;
        self.space();
        loop {
            self.continuation();
            if self.token("?.") {
                lhs = self.safe_access(lhs, depth, false)?
            } else if self.token("?[") {
                lhs = self.safe_access(lhs, depth, true)?
            } else if self.peek() == '?' && self.chars.clone().nth(1) != Some('?') {
                self.next();
                lhs = self.propagate(lhs)?
            } else if self.eat('[') {
                lhs = self.indexed(lhs, depth)?
            } else if self.peek() == '.' && self.chars.clone().nth(1) != Some('.') {
                self.next();
                lhs = self.read_member(lhs, depth)?;
            } else {
                break;
            }
            self.space()
        }
        loop {
            self.space();
            if self.chars.clone().take(2).eq("//".chars())
                || self.chars.clone().take(2).eq("/*".chars())
            {
                break;
            }
            let Some((op, prec)) = [
                ("**", 4),
                ("*", 2),
                ("/", 2),
                ("div", 2),
                ("%", 2),
                ("+", 1),
                ("-", 1),
            ]
            .into_iter()
            .find(|(op, p)| *p >= min && self.token(op)) else {
                break;
            };
            let rhs = self.expr(if op == "**" { prec } else { prec + 1 }, depth + 1)?;
            if matches!(lhs.ty, Type::Named(_)) && crate::math::name(lhs.ty).is_none() {
                lhs = self.operator(lhs, op, rhs)?;
                continue;
            }
            let result = lhs.binary(op, &rhs);
            lhs = match result {
                Err(e)
                    if (self.lazy > 0
                        || self.dynamic
                        || self
                            .chars
                            .clone()
                            .take_while(|&c| c != '\n')
                            .collect::<String>()
                            .split(|c| !ident_char(c))
                            .any(|s| s == "if"))
                        && (e == "Деление на ноль"
                            || e.starts_with("Переполнение")
                            || e.starts_with("Степень должна")) =>
                {
                    Value::runtime(lhs.ty, lhs.emit())
                        .binary(op, &rhs)
                        .map_err(|e| self.error(&e))?
                }
                other => other.map_err(|e| self.error(&e))?,
            };
        }
        Ok(lhs)
    }
    // Probe only a declaration prefix, without consuming a qualified name.
    fn shorthand(&self) -> bool {
        if !self.has_shorthand {
            return false;
        }
        let mut it = self.chars.clone();
        loop {
            if !it.next().is_some_and(|c| c == '_' || c.is_alphabetic()) {
                return false;
            }
            while it.peek().is_some_and(|c| ident_char(*c)) {
                it.next();
            }
            while matches!(it.peek(), Some(' ' | '\t')) {
                it.next();
            }
            match it.next() {
                Some(':') => return it.next() == Some('='),
                Some(',') => {
                    while matches!(it.peek(), Some(' ' | '\t')) {
                        it.next();
                    }
                }
                _ => return false,
            }
        }
    }
    fn statement(&mut self, head: String, depth: u32) -> Result<(), String> {
        self.space();
        let line = self.line;
        let mut multiline = false;
        match head.as_str() {
            "return" => {
                let v = if self.peek() == '\n'
                    || self.chars.clone().take(2).eq("//".chars())
                    || self.chars.clone().take(2).eq("/*".chars())
                {
                    None
                } else {
                    Some(self.return_expr()?)
                };
                self.emit_return(v)?;
                self.exits = true;
            }
            _ if self.peek() == ',' && !reserved(&head) => self.unpack(head, depth, line, "=")?,
            _ if self.peek() == '.'
                && self
                    .env
                    .get(&head)
                    .is_some_and(|b| matches!(b.ty, Type::Named(_))) =>
            {
                self.write_member(&head)?
            }
            _ if matches!(self.peek(), '.' | '[') => self.mutate(&head)?,
            "input" => {
                let v = self.builtin("input", 0)?;
                self.dynamic = true;
                writeln!(self.cpp, "{};", v.emit()).unwrap();
            }
            _ if self.peek() == '(' && head != "print" => {
                let (_, code) = self.call(&head, 0)?;
                writeln!(self.cpp, "{code};").unwrap();
            }
            "print" => {
                self.expect('(')?;
                self.space();
                let mut values = vec![];
                let mut output = String::new();
                self.cpp.push('{');
                if !self.eat(')') {
                    loop {
                        let v = self.expr(0, 0)?;
                        self.dynamic |= v.code.is_some();
                        if !values.is_empty() {
                            output.push_str("std::putchar(' ');")
                        }
                        let i = values.len();
                        writeln!(self.cpp, "auto out{i}={};", v.emit()).unwrap();
                        if matches!(v.ty, Type::Group(_) | Type::Named(_) | Type::Any) {
                            writeln!(output, "write_value(cel_show(out{i}));").unwrap()
                        } else {
                            writeln!(output, "write_value(out{i});").unwrap();
                        }
                        values.push(v.show());
                        if !self.eat(',') {
                            break;
                        }
                    }
                    self.expect(')')?;
                }
                self.cpp.push_str(&output);
                self.cpp.push_str("std::putchar('\\n');}\n");
                self.prints.push(Print(values.join(" ")));
            }
            "var" | "let" | "const" | ":=" => {
                let name = if depth == 0 {
                    self.declared()?
                } else {
                    self.name()?
                };
                self.space();
                if self.peek() == ',' && head != "const" {
                    self.unpack(name, depth, line, &head)?;
                    return self.advance(true);
                }
                if reserved(&name) || name == "self" || self.records.contains_key(&name) {
                    return Err(self.error("Зарезервированное имя"));
                }
                if self.env.get(&name).is_some_and(|b| b.depth == depth)
                    || (depth == 0 && self.overloads.contains_key(&name))
                {
                    return Err(self.error(&format!("{name} уже объявлена")));
                }
                if self.env.contains_key(&name) {
                    self.warning(&name)
                }
                let explicit = if head == ":=" {
                    self.expect(':')?;
                    None
                } else if self.eat(':') {
                    Some(self.type_name(0)?)
                } else {
                    None
                };
                let mut value = None;
                let ty = if self.eat('=') {
                    self.space();
                    if head == "let" && explicit.is_none() && self.declare_lambda(&name, depth)? {
                        return self.advance(true);
                    }
                    multiline = self.token("match");
                    let v = if multiline {
                        self.match_block(self.indent.unwrap(), depth, true)?
                            .unwrap()
                    } else {
                        self.typed_expr(explicit, 0)?
                    };
                    if head == "const" && !v.constant {
                        return Err(self.error("const требует константного выражения"));
                    }
                    let ty = explicit.unwrap_or(v.ty);
                    let mut v = v.cast(ty).map_err(|e| self.error(&e))?;
                    v.constant = head == "const";
                    value = Some(v);
                    ty
                } else {
                    if head != "var" {
                        return Err(self.error("Требуется начальное значение"));
                    }
                    explicit.ok_or_else(|| self.error("Укажите тип или начальное значение"))?
                };
                (self.report)(line, &name, ty);
                let slot = format!("v{line}");
                if let Some(v) = &value {
                    self.dynamic |= v.code.is_some()
                }
                let initial = value
                    .as_ref()
                    .map(|v| format!("={}", v.emit()))
                    .unwrap_or_default();
                if depth == 0 && !self.functions.is_empty() {
                    writeln!(
                        self.globals,
                        "static {} {slot}; static bool ready{slot};",
                        ty.native()
                    )
                    .unwrap();
                    if value.is_some() {
                        writeln!(self.cpp, "{slot}{initial}; ready{slot}=true;").unwrap()
                    }
                } else if let Some(post) = self
                    .loops
                    .last_mut()
                    .and_then(Option::as_mut)
                    .filter(|p| p.depth == depth)
                {
                    writeln!(post.declarations, "{} {slot};", ty.native()).unwrap();
                    if value.is_some() {
                        writeln!(self.cpp, "{slot}{initial};").unwrap()
                    }
                } else {
                    writeln!(self.cpp, "{} {slot}{initial};", ty.native()).unwrap();
                }
                self.env.insert(
                    name,
                    Binding {
                        depth,
                        slot,
                        ty,
                        value,
                        mutable: head != "let" && head != "const",
                    },
                );
            }
            _ => {
                let binding = self
                    .env
                    .get(&head)
                    .ok_or_else(|| self.error(&format!("Неизвестное имя {head}")))?;
                if !binding.mutable {
                    return Err(self.error(&format!("Нельзя изменить {head}")));
                }
                let global = binding.depth == 0 && !self.functions.is_empty();
                let ty = binding.ty;
                let slot = binding.slot.clone();
                let old = binding.value.as_ref().map(|v| {
                    if self.dynamic {
                        Value::runtime(
                            ty,
                            if global {
                                format!("load_global(ready{slot},{slot})")
                            } else {
                                slot.clone()
                            },
                        )
                    } else {
                        v.clone()
                    }
                });
                if self.token("??=") {
                    let old = old.ok_or_else(|| self.error("Uninitialized optional"))?;
                    if ty.optional().is_none() {
                        return Err(self.error("Expected optional variable for ??="));
                    }
                    self.dynamic = true;
                    self.lazy += 1;
                    let v = self.typed_expr(Some(ty), 0)?;
                    self.lazy -= 1;
                    writeln!(
                        self.cpp,
                        "if(!{}.has()){{{slot}={};}}",
                        old.emit(),
                        v.emit()
                    )
                    .unwrap();
                    return self.advance(true);
                }
                let op = ["**=", "div=", "+=", "-=", "*=", "/=", "%=", "++", "--", "="]
                    .into_iter()
                    .find(|op| self.token(op))
                    .ok_or_else(|| self.error("Ожидается присваивание"))?;
                let rhs = if matches!(op, "++" | "--") {
                    Value::number("1")?
                } else if op == "=" {
                    self.typed_expr(Some(ty), 0)?
                } else {
                    self.expr(0, 0)?
                };
                // Only a local slot cannot be reassigned by a call on the right.
                let append = (self.dynamic
                    && !global
                    && ty == Type::Str
                    && rhs.ty == Type::Str
                    && op == "+="
                    && old.is_some())
                .then(|| rhs.emit());
                let v = if append.is_some() {
                    Value::runtime(ty, slot.clone())
                } else if op == "=" {
                    rhs
                } else {
                    old.ok_or_else(|| self.error("Переменная не инициализирована"))?
                        .binary(&op[..op.len() - 1], &rhs)
                        .map_err(|e| self.error(&e))?
                };
                let mut v = v.cast(ty).map_err(|e| self.error(&e))?;
                v.constant = false;
                self.dynamic |= v.code.is_some();
                if let Some(text) = append {
                    writeln!(self.cpp, "str_append({slot},{text});").unwrap();
                } else {
                    writeln!(self.cpp, "{slot}={};", v.emit()).unwrap();
                }
                if global {
                    writeln!(self.cpp, "ready{slot}=true;").unwrap()
                }
                self.narrow.remove(&slot);
                self.env.get_mut(&head).unwrap().value = Some(v);
            }
        }
        if !multiline {
            self.advance(true)?
        }
        Ok(())
    }
    // Consume blank lines and comments, leaving the first token of a statement.
    fn advance(&mut self, mut end: bool) -> Result<(), String> {
        let mut indent = 0;
        loop {
            while matches!(self.peek(), ' ' | '\t' | '\r') {
                indent += match self.next() {
                    Some('\t') => 4,
                    Some(' ') => 1,
                    _ => 0,
                };
            }
            if self.chars.peek().is_none() {
                self.indent = None;
                return Ok(());
            }
            if self.eat('\n') {
                end = false;
                indent = 0;
                continue;
            }
            if self.token("//") {
                while self.peek() != '\n' {
                    self.next();
                }
                continue;
            }
            if self.token("/*") {
                while !self.token("*/") {
                    match self.next() {
                        Some('\n') => {
                            end = false;
                            indent = 0
                        }
                        None => return Err(self.error("Комментарий не закрыт")),
                        _ => {}
                    }
                }
                continue;
            }
            if end {
                return Err(self.error("Ожидается перевод строки"));
            }
            self.indent = Some(indent);
            return Ok(());
        }
    }
    fn suite(&mut self, parent: usize, depth: u32) -> Result<(), String> {
        self.expect(':')?;
        self.advance(true)?;
        let child = self
            .indent
            .filter(|&i| i > parent)
            .ok_or_else(|| self.error("Ожидается блок с отступом"))?;
        self.cpp.push_str(BLOCK_OPEN);
        let outer = self.env.clone();
        self.block(child, depth + 1)?;
        // Restore shadowed bindings before merging initialization facts.
        // Post-test loops keep direct locals visible until the test.
        let post = self
            .loops
            .last()
            .and_then(Option::as_ref)
            .is_some_and(|p| p.depth == depth + 1);
        if !post {
            self.env.retain(|k, _| outer.contains_key(k));
            for (name, b) in outer {
                if self.env[&name].slot != b.slot {
                    self.env.insert(name, b);
                }
            }
        }
        self.cpp.push_str(BLOCK_CLOSE);
        Ok(())
    }
    fn condition(&mut self) -> Result<String, String> {
        let v = self.expr(0, 0)?;
        self.boolean(&v)
    }
    fn branch(&mut self, indent: usize, depth: u32) -> Result<(), String> {
        let outer = self.env.clone();
        let mut initialized = outer.keys().cloned().collect::<Vec<_>>();
        let mut otherwise = false;
        let mut all_exit = true;
        let mut fact = None;
        loop {
            if !otherwise {
                fact = self.null_test();
                let before = self.calls.len();
                let test = self.condition()?;
                if self.calls[before..]
                    .iter()
                    .any(|(_, _, line)| self.definitions.contains_key(line))
                    && fact.as_ref().is_some_and(|(slot, _)| {
                        self.env
                            .values()
                            .any(|b| b.depth == 0 && b.mutable && b.slot == *slot)
                    })
                {
                    fact = None
                }
                writeln!(self.cpp, "if ({test})").unwrap();
            }
            let added = fact
                .as_ref()
                .filter(|(slot, yes)| *yes != otherwise && self.narrow.insert(slot.clone()));
            self.suite(indent, depth)?;
            if let Some((slot, _)) = added {
                self.narrow.remove(slot);
            }
            if !self.exits {
                all_exit = false;
                initialized.retain(|k| self.env[k].value.is_some());
            }
            self.env = outer.clone();
            if otherwise || self.indent != Some(indent) {
                break;
            }
            if self.token("elif") {
                self.cpp.push_str("else ")
            } else if self.token("else") {
                self.cpp.push_str("else ");
                otherwise = true
            } else {
                break;
            }
        }
        if !otherwise && all_exit {
            if let Some((slot, false)) = fact {
                self.narrow.insert(slot);
            }
        }
        self.exits = otherwise && all_exit;
        if otherwise && !all_exit {
            self.merge_initialized(initialized)
        }
        Ok(())
    }
    // Both forms share scalar patterns. Evaluate the subject once even for a
    // comma-separated case and require total coverage before emitting a result.
    fn match_block(
        &mut self,
        indent: usize,
        depth: u32,
        expression: bool,
    ) -> Result<Option<Value>, String> {
        self.dynamic = true;
        let slot = format!("m{}", self.line);
        let subject = self.expr(0, 0)?;
        self.expect(':')?;
        self.advance(true)?;
        let level = self
            .indent
            .filter(|&i| i > indent)
            .ok_or_else(|| self.error("Ожидается case с отступом"))?;
        writeln!(self.cpp, "auto {slot}={};", subject.emit()).unwrap();
        let outer = self.env.clone();
        let mut initialized = outer.keys().cloned().collect::<Vec<_>>();
        let enumeration = self
            .records
            .get(&subject.ty.label())
            .filter(|d| d.enumeration)
            .cloned();
        let mut seen = HashSet::new();
        let mut exhaustive = false;
        let mut all_exit = true;
        let mut first = true;
        let mut ty = None;
        let mut result = String::new();
        while self.indent == Some(level) {
            if !self.token("case") {
                return Err(self.error("Ожидается case"));
            }
            if exhaustive {
                return Err(self.error("Недостижимый case"));
            }
            self.space();
            let mut tests = vec![];
            if self.token("_") {
                exhaustive = true
            } else if let Some(d) = &enumeration {
                self.variant_pattern(d, &slot, depth, &mut seen, &mut tests)?;
                exhaustive = seen.len() == d.variants.len();
            } else {
                loop {
                    let pattern = self.expr(1, 0)?;
                    if !pattern.constant {
                        return Err(self.error("В case требуется константа"));
                    }
                    let pattern = pattern.cast(subject.ty).map_err(|e| self.error(&e))?;
                    if self.token("..") {
                        if !matches!(subject.ty, Type::I(_) | Type::U(_)) {
                            return Err(self.error("Для диапазона требуется целое число"));
                        }
                        let op = if self.eat('=') { "<=" } else { "<" };
                        let end = self
                            .expr(1, 0)?
                            .cast(subject.ty)
                            .map_err(|e| self.error(&e))?;
                        if !end.constant {
                            return Err(self.error("Ожидается константная граница"));
                        }
                        tests.push(format!(
                            "({slot}>={} && {slot}{op}{})",
                            pattern.emit(),
                            end.emit()
                        ))
                    } else {
                        if !seen.insert(pattern.show()) {
                            return Err(self.error("Повтор значения case"));
                        }
                        tests.push(format!("({slot}=={})", pattern.emit()));
                        exhaustive = subject.ty == Type::Bool && seen.len() == 2;
                    }
                    if !self.eat(',') {
                        break;
                    }
                }
            }
            self.space();
            let condition = tests.join(" || ");
            if expression {
                if !self.token("=>") {
                    return Err(self.error("Ожидается =>"));
                }
                let v = self.expr(0, 0)?;
                let v = v
                    .cast(*ty.get_or_insert(v.ty))
                    .map_err(|e| self.error(&e))?;
                if !exhaustive {
                    write!(result, "({condition}) ? ").unwrap()
                }
                result.push_str(&v.emit());
                if !exhaustive {
                    result.push_str(" : ")
                }
                self.advance(true)?;
                self.env = outer.clone();
            } else {
                if !first {
                    self.cpp.push_str("else ")
                }
                if !exhaustive {
                    writeln!(self.cpp, "if({condition})").unwrap()
                }
                self.suite(level, depth + 1)?;
                if !self.exits {
                    all_exit = false;
                    initialized.retain(|k| {
                        outer[k].value.is_some()
                            || (self.env[k].slot == outer[k].slot && self.env[k].value.is_some())
                    });
                }
                self.env = outer.clone();
            }
            first = false;
        }
        if !exhaustive {
            if let Some(d) = enumeration {
                let missing = d
                    .variants
                    .iter()
                    .filter(|v| !seen.contains(&v.name))
                    .map(|v| format!("{}.{}", d.ty.label(), v.name))
                    .collect::<Vec<_>>();
                return Err(
                    self.error(&format!("Неполный match. Пропущены {}", missing.join(", ")))
                );
            }
            return Err(self.error("Неполный match. Добавьте case _"));
        }
        self.exits = !expression && all_exit;
        if !expression && !all_exit {
            self.merge_initialized(initialized)
        }
        Ok(ty.map(|t| Value::runtime(t, format!("({result})"))))
    }
    fn merge_initialized(&mut self, initialized: Vec<String>) {
        for k in initialized {
            let b = self.env.get_mut(&k).unwrap();
            if b.value.is_none() {
                b.value = Some(Value::runtime(b.ty, b.slot.clone()))
            }
        }
    }
    fn repetition(&mut self, kind: &str, indent: usize, depth: u32) -> Result<(), String> {
        let outer = self.env.clone();
        let n = self.line;
        let mut iteration = None;
        let mut loop_fact = None;
        match kind {
            "repeat" => {
                let count = self.typed_expr(Some(Type::I(64)), 0)?;
                iteration = Some(Source::Range(
                    format!("Range{{0,{},1,false}}", count.emit()),
                    true,
                ));
                if self.token("as") {
                    let name = self.name()?;
                    if reserved(&name) || name == "self" {
                        return Err(self.error("Зарезервированное имя"));
                    }
                    if self.env.contains_key(&name) {
                        self.warning(&name)
                    }
                    let slot = format!("v{n}");
                    let ty = Type::I(64);
                    (self.report)(n, &name, ty);
                    self.env.insert(
                        name,
                        Binding {
                            depth: depth + 1,
                            ty,
                            mutable: false,
                            value: Some(Value::runtime(ty, slot.clone())),
                            slot,
                        },
                    );
                }
            }
            "for" => {
                let name = self.name()?;
                self.space();
                if reserved(&name) || !self.token("in") {
                    return Err(self.error("Ожидается for имя in диапазон"));
                }
                if self.env.contains_key(&name) {
                    self.warning(&name)
                }
                let slot = format!("v{n}");
                let src = self.iterable(0)?;
                let ty = src.item();
                iteration = Some(src);
                (self.report)(n, &name, ty);
                self.env.insert(
                    name,
                    Binding {
                        depth: depth + 1,
                        ty,
                        value: Some(Value::runtime(ty, slot.clone())),
                        mutable: false,
                        slot,
                    },
                );
            }
            "while" => {
                let mut fact = self.null_test();
                let before = self.calls.len();
                let test = self.condition()?;
                if self.calls[before..]
                    .iter()
                    .any(|(_, _, line)| self.definitions.contains_key(line))
                    && fact.as_ref().is_some_and(|(slot, _)| {
                        self.env
                            .values()
                            .any(|b| b.depth == 0 && b.mutable && b.slot == *slot)
                    })
                {
                    fact = None
                }
                if let Some((slot, true)) = fact {
                    if self.narrow.insert(slot.clone()) {
                        loop_fact = Some(slot)
                    }
                }
                writeln!(self.cpp, "while({test})").unwrap();
            }
            "loop" => self.cpp.push_str("while(true)"),
            "do" => self.cpp.push_str("{\n"),
            _ => unreachable!(),
        }
        let start = self.cpp.len();
        self.loops.push((kind == "do").then(|| PostTest {
            depth: depth + 1,
            declarations: String::new(),
            continued: None,
        }));
        self.last_growth = None;
        self.suite(indent, depth)?;
        if let Some(slot) = loop_fact {
            self.narrow.remove(&slot);
        }
        let post = self.loops.pop().unwrap();
        if let Some(src) = iteration {
            // Only preallocate a sole append, or a table insertion keyed
            // by the ascending induction variable. Bounds run exactly once.
            let reserve = match (&src, &self.last_growth) {
                (Source::Range(_, narrow), Some(g))
                    if g.begin == start + BLOCK_OPEN.len()
                        && g.end + BLOCK_CLOSE.len() == self.cpp.len()
                        && g.key
                            .as_ref()
                            .is_none_or(|key| *narrow && key == &format!("v{n}")) =>
                {
                    format!("{}.grow_for(r{n});", g.target)
                }
                _ => String::new(),
            };
            let prefix = src.start(&format!("r{n}"), &format!("v{n}"), &reserve);
            self.cpp.insert_str(start, &format!("{{{prefix}"));
            self.cpp.push_str("}}\n")
        }
        if let Some(post) = post {
            if self.indent != Some(indent) || !self.token("while") {
                return Err(self.error("После do ожидается while"));
            }
            if let Some(slots) = post.continued {
                for binding in self.env.values_mut() {
                    if !slots.contains(&binding.slot) {
                        binding.value = None
                    }
                }
            }
            let test = self.condition()?;
            self.cpp.insert_str(start, &(post.declarations + "do "));
            writeln!(self.cpp, "while({test}); }}").unwrap();
            self.advance(true)?;
        }
        self.env = outer;
        self.exits = false;
        Ok(())
    }
    // Check tests in every mode. Only test builds retain their native code.
    fn test_block(&mut self) -> Result<(), String> {
        let line = self.line;
        let local = line > self.modules.map_or(0, modules::Modules::offset);
        let title = self.string(0, true)?;
        let name = title.show();
        if name.trim().is_empty() || name.contains(['\n', '\r']) {
            return Err(self.error("Expected a nonempty test name"));
        }
        if local && self.tests.iter().any(|(_, other)| other == &name) {
            return Err(self.error("Duplicate test name"));
        }
        let outer = self.env.clone();
        let dynamic = self.dynamic;
        let prints = self.prints.len();
        let start = self.cpp.len();
        self.dynamic = true;
        self.suite(0, 0)?;
        self.env = outer;
        self.dynamic = dynamic;
        self.exits = false;
        self.prints.truncate(prints);
        if local {
            let number = line - self.modules.map_or(0, modules::Modules::offset);
            self.tests.push((number, name));
            if self.testing {
                writeln!(
                    self.test_code,
                    "if(argc==2 && std::atoi(argv[1])=={number}){}",
                    &self.cpp[start..]
                )
                .unwrap();
            }
        }
        self.cpp.truncate(start);
        Ok(())
    }
    fn block(&mut self, indent: usize, depth: u32) -> Result<(), String> {
        if depth > 64 {
            return Err(self.error("Слишком глубокая вложенность блоков"));
        }
        let mut exited = false;
        self.exits = false;
        while let Some(i) = self.indent {
            if i < indent {
                break;
            }
            if i > indent {
                return Err(self.error("Лишний отступ"));
            }
            exited |= self.exits;
            self.exits = false;
            let head = if self.shorthand() {
                ":=".to_owned()
            } else {
                self.reference()?
            };
            if depth == 0
                && self.entry.is_some()
                && self.scope().is_none_or(|s| s.prefix.is_empty())
                && !matches!(
                    head.as_str(),
                    "unit" | "type" | "test" | "func" | "const" | "struct" | "enum"
                )
            {
                return Err(self.error("Нельзя совмещать main с исполняемым кодом верхнего уровня"));
            }
            self.space();
            match head.as_str() {
                "unit" | "type" if depth == 0 => {
                    self.skip_line()?;
                    continue;
                }
                "struct" | "enum" => {
                    if depth != 0 {
                        return Err(self.error("Тип объявляется на уровне модуля"));
                    }
                    self.record_body()?;
                    continue;
                }
                "func" => {
                    if depth != 0 {
                        return Err(self.error("Функции объявляются на уровне модуля"));
                    }
                    self.definition()?;
                    continue;
                }
                "if" | "while" | "for" | "repeat" | "loop" | "do" => {
                    self.dynamic = true;
                    if head == "if" {
                        self.branch(indent, depth)?
                    } else {
                        self.repetition(&head, indent, depth)?
                    }
                    continue;
                }
                "test" => {
                    if depth != 0 {
                        return Err(self.error("test requires module scope"));
                    }
                    self.test_block()?;
                    continue;
                }
                "try" => {
                    self.try_block(indent, depth)?;
                    continue;
                }
                "with" => {
                    self.with_file(indent, depth)?;
                    continue;
                }
                "defer" => {
                    self.deferred(depth)?;
                    continue;
                }
                "raise" => self.raise_error()?,
                "return" if self.cleanup => return Err(self.error("Cannot return from cleanup")),
                "assert" => {
                    let position = format!("{}:1", self.line);
                    let location = self
                        .modules
                        .map_or_else(|| position.clone(), |m| m.location(&position, false));
                    // Module paths can contain quotes. Encode every source byte.
                    let label = location
                        .bytes()
                        .map(|b| format!("\\x{b:02x}"))
                        .collect::<String>();
                    let condition = self.condition()?;
                    self.dynamic = true;
                    writeln!(
                        self.cpp,
                        r#"if(!({condition}))fail("{label}: E0501 · Assertion failed");"#
                    )
                    .unwrap();
                }
                "pass" => {}
                "break" | "continue" => {
                    if self.loops.is_empty() {
                        return Err(self.error("Оператор допустим только в цикле"));
                    }
                    if head == "continue" {
                        if let Some(Some(post)) = self.loops.last_mut() {
                            let slots: HashSet<_> = self
                                .env
                                .values()
                                .filter(|b| b.value.is_some())
                                .map(|b| b.slot.clone())
                                .collect();
                            if let Some(prev) = &mut post.continued {
                                prev.retain(|s| slots.contains(s))
                            } else {
                                post.continued = Some(slots)
                            }
                        }
                    }
                    self.exits = true;
                    writeln!(self.cpp, "{head};").unwrap();
                }
                "elif" | "else" => return Err(self.error("Нет соответствующего if")),
                "match" => {
                    self.match_block(indent, depth, false)?;
                    continue;
                }
                _ => {
                    self.statement(head, depth)?;
                    continue;
                }
            }
            self.advance(true)?;
        }
        self.exits |= exited;
        Ok(())
    }
    fn program(mut self) -> Result<Program, String> {
        self.advance(false)?;
        self.block(0, 0)?;
        if self.testing {
            self.entry = None;
            self.dynamic = true;
            self.cpp.push_str(&self.test_code);
        }
        self.finish();
        Ok(Program {
            tests: self.tests,
            globals: self.globals,
            warnings: self.warnings,
            calls: self.calls,
            prints: self.prints,
            native: self.dynamic.then_some(self.cpp),
        })
    }
}
fn ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
// Reuse the lexer to ignore test-like lines inside comments and long strings.
pub fn contains_tests(source: &str) -> Result<bool, String> {
    if !source.contains("test") {
        return Ok(false);
    }
    let mut scan = Parser::new(source, &|_, _, _| {});
    scan.advance(false)?;
    while let Some(indent) = scan.indent {
        if indent == 0 && scan.token("test") {
            return Ok(true);
        }
        scan.skip_line()?;
    }
    Ok(false)
}
#[cfg(test)]
pub fn parse(source: &str) -> Result<Program, String> {
    analyze(source, None, false, &|_, _, _| {})
}
pub fn analyze(
    source: &str,
    modules: Option<&modules::Modules>,
    testing: bool,
    report: &dyn Fn(usize, &str, Type),
) -> Result<Program, String> {
    crate::math::reset();
    let mut parser = Parser::new(source, report);
    if source.contains("unit") || source.contains("type") {
        let mut scan = Parser::new(source, &|_, _, _| {});
        scan.advance(false)?;
        while let Some(i) = scan.indent {
            let is_type = i == 0 && scan.token("type");
            if i == 0 && (is_type || scan.token("unit")) {
                let n = scan.name()?;
                scan.space();
                let spec = if scan.eat('=') {
                    Some(
                        scan.chars
                            .clone()
                            .take_while(|c| *c != '\n')
                            .collect::<String>()
                            .split("//")
                            .next()
                            .unwrap()
                            .split_whitespace()
                            .collect::<String>(),
                    )
                } else {
                    None
                };
                if spec.is_none()
                    && scan.peek() != '\n'
                    && !scan.chars.clone().take(2).eq("//".chars())
                {
                    return Err(scan.error("Unexpected unit declaration suffix"));
                }
                crate::math::declare(&n, spec.as_deref(), is_type).map_err(|e| scan.error(&e))?;
            }
            scan.skip_line()?;
        }
    }
    parser.testing = testing;
    parser.has_shorthand = source.contains(":=");
    parser.modules = modules.filter(|m| !m.scopes.is_empty());
    if let Some(m) = modules {
        for (module, &id) in &m.io {
            parser.add_io(module, id, m.scopes[id].start + 1);
        }
    }
    if let Some((m, id)) = modules.and_then(|m| m.canvas.map(|id| (m, id))) {
        parser.add_canvas(id, m.scopes[id].start + 1);
    }
    if let Some((m, id)) = modules.and_then(|m| m.math.map(|id| (m, id))) {
        parser.add_math(id, m.scopes[id].start + 1);
    }
    if !parser.functions.is_empty()
        || source.contains("func")
        || source.contains("struct")
        || source.contains("enum")
    {
        parser.index(source)?
    }
    parser.program()
}
impl<'a> Parser<'a> {
    fn new(source: &'a str, report: &'a dyn Fn(usize, &str, Type)) -> Self {
        Parser {
            tests: vec![],
            test_code: String::new(),
            testing: false,
            has_shorthand: false,
            modules: None,
            entry: None,
            functions: vec![],
            overloads: HashMap::new(),
            definitions: HashMap::new(),
            records: HashMap::new(),
            current: None,
            defs: String::new(),
            globals: String::new(),
            warnings: vec![],
            exits: false,
            calls: vec![],
            cpp: String::new(),
            prints: vec![],
            dynamic: false,
            expected: None,
            last_growth: None,
            indent: None,
            loops: vec![],
            lazy: 0,
            lambdas: HashMap::new(),
            narrow: HashSet::new(),
            cleanup: false,
            report,
            chars: source.trim_start_matches('\u{feff}').chars().peekable(),
            env: HashMap::new(),
            line: 1,
            column: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn output(code: &str, result: &str) {
        let actual = parse(code)
            .unwrap()
            .prints
            .into_iter()
            .map(|s| s.0)
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(actual, result, "{code}");
    }
    fn invalid(code: &str) {
        assert!(parse(code).is_err(), "accepted {code}")
    }
    #[test]
    fn comments() {
        output(
            "// hi\r\nprint(\"//\") /* *** */\nprint(\"Привет\")",
            "//\nПривет",
        )
    }
    #[test]
    fn escaping() {
        output(r#"print("{{}}\t\"\\\n")"#, "{}\t\"\\\n")
    }
    #[test]
    fn malformed() {
        for s in [
            "print(\"oops",
            "print(\"hi\"",
            "print(\"a\") print(\"b\")",
            "/*",
            "print(\"{x}\")",
            "print(1 + )",
            "print(2***3)",
            "var x = 1__0",
            "var x = 1e-",
            "print('ab')",
        ] {
            invalid(s)
        }
        assert!(parse("\nprint(unknown)").unwrap_err().starts_with("2:"));
    }
    #[test]
    fn variables() {
        output("var сумма: int\nсумма = 5\nlet old = сумма\nсумма *= 3\nсумма--\nсумма++\nprint(old, сумма)","5 15");
        output("const A = 2 ** 3\nconst B = A + 2\nvar x = B\nx div= 3\nx **= 2\nx %= 5\nx -= 1\nprint(x)","3")
    }
    #[test]
    fn binding_errors() {
        for s in [
            "var x",
            "var x: int\nprint(x)",
            "let y = 0\ny++",
            "const f = 1\nf = 2",
            "var a = 1\nconst b = a",
            "var a = 2\nvar a = 3",
            "a = 1",
            "print(b)",
            "var u: unknown = 1",
            "var n = 4\nn = 2.5",
            "var a: str = 'a'",
            "var x: bool = 1",
            "var x = true + 1",
        ] {
            invalid(s)
        }
    }
    #[test]
    fn precedence() {
        output(
            "print(2+3*4, (2+3)*4, -2**2, (-2)**2, 2**3**2, 10-3-1)",
            "14 20 -4 4 512 6",
        );
        output(
            "print(-7 div 2,-7%2,7 div -2,7 % -2,7/2,3.5*2)",
            "-4 1 -4 -1 3.5 7.0",
        );
    }
    #[test]
    fn scalar_types() {
        output("let name: str = \"Мир\"\nlet emoji: char = '🚀'\nvar ok: bool = true\nprint(\"Привет, \" + name, emoji, ok, false)","Привет, Мир 🚀 true false");
        output(
            "print(0xFF,0b101,0o77,1_000,1.2e+2,3.25f32,7u8)",
            "255 5 63 1000 120.0 3.25 7",
        )
    }
    #[test]
    fn boundaries() {
        for n in [8, 16, 32, 64, 128] {
            let hi = u128::MAX >> (128 - n);
            let max = hi / 2;
            output(
                &format!(
                    "var x: u{n} = {hi}u{n}\nprint(x, -{}i{n}, {max}i{n})",
                    max + 1
                ),
                &format!("{hi} -{} {max}", max + 1),
            );
            invalid(&format!("var x: u{n} = {hi}u{n}\nx++"));
            invalid(&format!("var x: i{n} = {max}i{n}\nx++"));
        }
        for s in [
            "var x: byte = 256",
            "print(1 div 0)",
            "print(5%0)",
            "print(2 ** 63)",
            "var a: uint = -1",
            "var b: u8 = 0\nb--",
            "var a = 1\na /= 2",
        ] {
            invalid(s)
        }
    }
    #[test]
    fn conversions() {
        output(
            "var x: i32 = 2\nlet y: float = x\nlet z: uint = 1\nprint(y,z)",
            "2.0 1",
        );
        invalid("var x = 2\nlet y: float = x");
        invalid("var x: float = 9007199254740993");
        invalid("var x: f32 = 16777217");
        invalid("var a: i32 = 5\nvar b: i8 = a");
    }
}
