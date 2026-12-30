// UTF-8 literals and built-ins. Only validated numeric format parameters
// reach the generated C++ code; source bytes are escaped by Value::emit.
use super::*;
use Type::*;

impl Parser<'_> {
    fn formatted(&mut self, value: Value) -> Result<Value, String> {
        let mut base = 10;
        let mut width = 0usize;
        let mut precision = None;
        if self.eat(':') {
            if self.eat('.') {
                precision = Some(self.format_number()?);
                if !self.eat('f') || !matches!(value.ty, F(_) | I(_) | U(_)) {
                    return Err(self.error("Формат .Nf требует число"));
                }
            } else {
                if !matches!(value.ty, I(_) | U(_)) {
                    return Err(self.error("Ожидается целое число для формата"));
                }
                if self.eat('0') {
                    width = self.format_number()?
                }
                if self.eat('x') {
                    base = 16
                } else if self.eat('b') {
                    base = 2
                } else if width == 0 {
                    return Err(self.error("Неизвестный формат"));
                }
            }
        }
        self.expect('}')?;
        if matches!(value.ty, Group(_) | Named(_) | Any) {
            return Ok(Value::runtime(Str, format!("cel_show({})", value.emit())));
        }
        if value.code.is_none() {
            let raw = value.show();
            let mut s = if let Some(n) = precision {
                match value.ty {
                    I(_) | U(_) => {
                        if n == 0 {
                            raw
                        } else {
                            format!("{raw}.{}", "0".repeat(n))
                        }
                    }
                    _ => format!(
                        "{:.*}",
                        n,
                        raw.parse::<f64>()
                            .map_err(|_| self.error("Ожидается число"))?
                    ),
                }
            } else if base != 10 {
                let n = raw
                    .trim_start_matches('-')
                    .parse::<u128>()
                    .map_err(|_| self.error("Ожидается целое число"))?;
                let mut s = if base == 2 {
                    format!("{n:b}")
                } else {
                    format!("{n:x}")
                };
                if raw.starts_with('-') {
                    s.insert(0, '-')
                }
                s
            } else {
                raw
            };
            if width > s.len() {
                s.insert_str(
                    usize::from(s.starts_with('-')),
                    &"0".repeat(width - s.len()),
                )
            }
            let mut text = Value::text(s, Str);
            text.constant = value.constant;
            Ok(text)
        } else {
            Ok(Value::runtime(
                Str,
                format!(
                    "str_format({},{base},{width},{})",
                    value.emit(),
                    precision.map_or(-1, |n| n as i32)
                ),
            ))
        }
    }
    fn format_number(&mut self) -> Result<usize, String> {
        let mut s = String::new();
        while self.peek().is_ascii_digit() {
            s.push(self.next().unwrap())
        }
        s.parse()
            .ok()
            .filter(|&n| n <= 1000)
            .ok_or_else(|| self.error("Ожидается число от 0 до 1000"))
    }
    pub(super) fn string(&mut self, depth: u32, raw: bool) -> Result<Value, String> {
        self.expect('"')?;
        let multi = self.token("\"\"");
        let mut parts = vec![];
        let mut text = String::new();
        let mut constant = true;
        loop {
            if multi && self.token("\"\"\"") {
                break;
            }
            match self.next() {
                None => return Err(self.error("Строка не закрыта")),
                Some('\n' | '\r') if !multi => return Err(self.error("Строка не закрыта")),
                Some('\0') => return Err(self.error("Нулевой байт в строке")),
                Some('"') if !multi => break,
                Some('\\') if !raw => text.push(match self.next() {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('r') => '\r',
                    Some('"') => '"',
                    Some('\\') => '\\',
                    _ => return Err(self.error("Неизвестная escape-последовательность")),
                }),
                Some('{') if !raw => {
                    if self.eat('{') {
                        text.push('{');
                        continue;
                    }
                    let expr = self.expr(0, depth + 1)?;
                    let segment = self.formatted(expr)?;
                    constant &= segment.constant;
                    if segment.code.is_some() {
                        if !text.is_empty() {
                            parts.push(Value::text(std::mem::take(&mut text), Str).emit())
                        }
                        parts.push(segment.emit())
                    } else {
                        text.push_str(&segment.show())
                    }
                }
                Some('}') if !raw => {
                    if !self.eat('}') {
                        return Err(self.error("Для вывода } удвойте скобку"));
                    }
                    text.push('}')
                }
                Some(c) => text.push(c),
            }
            if text.len() > 4_000_000 {
                return Err(self.error("Слишком длинная строка"));
            }
        }
        let mut v = Value::text(text, Str);
        v.constant = constant;
        if parts.is_empty() {
            return Ok(v);
        }
        parts.push(v.emit());
        Ok(Value::runtime(
            Str,
            format!("str_join({{{}}})", parts.join(",")),
        ))
    }

    pub(super) fn builtin(&mut self, name: &str, depth: u32) -> Result<Value, String> {
        self.expect('(')?;
        self.space();
        if name == "input" && self.eat(')') {
            return Ok(Value::runtime(Str, "str_input(str())".into()));
        }
        let v = self.expr(0, depth + 1)?;
        self.expect(')')?;
        match (name, v.ty) {
            ("input", Str) => Ok(Value::runtime(Str, format!("str_input({})", v.emit()))),
            ("len", Group(_)) if v.ty.group().is_some() => {
                Ok(Value::runtime(I(64), format!("{}.size()", v.emit())))
            }
            ("str", Group(_) | Named(_) | Any) => {
                Ok(Value::runtime(Str, format!("cel_show({})", v.emit())))
            }
            ("len", Str | Char) => {
                if v.code.is_none() {
                    let mut n = Value::number(&v.show().chars().count().to_string())?;
                    n.constant = v.constant;
                    return Ok(n);
                }
                Ok(Value::runtime(I(64), format!("str_len({})", v.emit())))
            }
            ("str", _) => {
                if v.code.is_none() {
                    let mut s = Value::text(v.show(), Str);
                    s.constant = v.constant;
                    return Ok(s);
                }
                Ok(Value::runtime(Str, format!("str_format({})", v.emit())))
            }
            ("int", Str | Char | I(_) | U(_) | F(_)) => {
                Ok(Value::runtime(I(64), format!("str_int({})", v.emit())))
            }
            ("float", Str | Char | I(_) | U(_) | F(_)) => Ok(Value::runtime(
                F(64),
                format!("f64(str_float({}))", v.emit()),
            )),
            _ => Err(self.error(&format!("Неверный тип аргумента {name}"))),
        }
    }

    pub(super) fn subscript(&mut self, v: Value, depth: u32) -> Result<Value, String> {
        if v.ty != Str {
            return Err(self.error("Для индексации требуется str"));
        }
        let mut args = vec![];
        loop {
            self.space();
            if matches!(self.peek(), ':' | ']') {
                args.push("Index{}".to_string())
            } else {
                let index = self
                    .expr(0, depth + 1)?
                    .cast(I(64))
                    .map_err(|_| self.error("Индекс должен быть int"))?;
                args.push(format!("Index{{true,{}}}", index.emit()));
            }
            if !self.eat(':') {
                break;
            }
            if args.len() >= 3 {
                return Err(self.error("Лишняя граница среза"));
            }
        }
        self.expect(']')?;
        let single = args.len() == 1;
        if single && args[0] == "Index{}" {
            return Err(self.error("Ожидается индекс"));
        }
        Ok(Value::runtime(
            if single { Char } else { Str },
            format!("Slice{{{},{}}}.take({single})", v.emit(), args.join(",")),
        ))
    }
}
