// Module signatures are known before lowering any call sites.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Output {
    Infer,
    Void,
    Typed(Type),
}

#[derive(Clone)]
struct Param {
    name: String,
    ty: Type,
    default: Option<Value>,
}

#[derive(Clone)]
pub(super) struct Function {
    pub(super) name: String,
    line: usize,
    args: Vec<Param>,
    pub(super) result: Output,
    factory: Option<String>,
    indent: usize,
    pub(super) mutating: bool,
}

impl Function {
    pub(super) fn factory(
        name: String,
        line: usize,
        ty: Type,
        fields: &[super::records::Field],
        native: String,
    ) -> Self {
        let args = fields
            .iter()
            .map(|f| Param {
                name: f.name.clone(),
                ty: f.ty,
                default: f.default.clone(),
            })
            .collect();
        Self {
            name,
            line,
            args,
            result: Output::Typed(ty),
            factory: Some(native),
            indent: 0,
            mutating: false,
        }
    }
    fn prototype(&self) -> String {
        let ret = match self.result {
            Output::Typed(t) => t.native(),
            _ => "void".into(),
        };
        let args = self
            .args
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if self.indent > 0 && i == 0 {
                    format!(
                        "{}{}& p0",
                        if self.mutating { "" } else { "const " },
                        p.ty.native()
                    )
                } else {
                    format!("{} p{i}", p.ty.native())
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        // One translation unit owns the entire module graph. Internal
        // linkage lets Clang remove unused declarations and inline across files.
        format!("static {ret} fn{}({args})", self.line)
    }
    fn bind(&self, args: &[(Option<String>, Value)]) -> Option<((usize, usize), String)> {
        let mut slots = vec![None; self.args.len()];
        let mut score = (0, 0);
        let mut setup = String::new();
        for (i, (label, value)) in args.iter().enumerate() {
            let j = match label {
                Some(label) => self.args.iter().position(|p| p.name == *label)?,
                None => i,
            };
            let param = self.args.get(j)?;
            if slots[j].is_some() {
                return None;
            }
            // Pixel coordinates often come directly from a loop counter.
            // Require an exact representation for dynamic integer arguments.
            let cast = if param.ty == Type::F(64)
                && matches!(value.ty, Type::I(_) | Type::U(_))
                && !value.constant
                && self
                    .factory
                    .as_deref()
                    .is_some_and(|s| s.starts_with("Canvas::"))
            {
                Value::runtime(param.ty, format!("exact<f64>({})", value.emit()))
            } else {
                value.cast(param.ty).ok()?
            };
            if param.ty != value.ty {
                score.0 += 1
            }
            // C++ does not fix function argument order. Materialize in source
            // order before arranging named arguments in parameter order.
            if args.len() > 1 {
                // A final IO argument cannot be invalidated by later arguments.
                // Bind string temporaries and large buffers without copying.
                let mode = if i + 1 == args.len()
                    && self
                        .factory
                        .as_deref()
                        .is_some_and(|f| f.starts_with("IO::"))
                {
                    "&&"
                } else if i == 0 && self.indent > 0 {
                    if self.mutating {
                        "&"
                    } else {
                        "&&"
                    }
                } else {
                    ""
                };
                write!(setup, "auto{mode} a{i}={};", cast.emit()).unwrap();
                slots[j] = Some(format!("a{i}"));
            } else {
                slots[j] = Some(cast.emit())
            }
        }
        let mut actual = Vec::new();
        for (slot, param) in slots.into_iter().zip(&self.args) {
            actual.push(if let Some(s) = slot {
                s
            } else {
                score.1 += 1;
                param.default.as_ref()?.emit()
            });
        }
        let callee = self
            .factory
            .clone()
            .unwrap_or_else(|| format!("fn{}", self.line));
        let call = format!("{callee}({})", actual.join(","));
        Some((
            score,
            if setup.is_empty() {
                call
            } else {
                format!("([&](){{{setup}return {call};}}())")
            },
        ))
    }
}

impl<'a> Parser<'a> {
    pub(super) fn add_canvas(&mut self, id: usize, line: usize) {
        for row in modules::OBJECTS.lines() {
            let mut parts = row.split_whitespace();
            let class = parts.next().unwrap();
            let name = format!("#{id}:{class}");
            let ty = Type::declared(&name);
            let fields = parts
                .map(|s| {
                    let (field, t) = s.split_once(':').unwrap_or((s, "float"));
                    super::records::Field {
                        name: field.into(),
                        ty: Type::named(t).unwrap(),
                        default: None,
                        mutable: class != "Texture",
                    }
                })
                .collect();
            writeln!(self.globals, "using {}=Canvas::Handle;", ty.native()).unwrap();
            self.records.insert(name, Record::builtin(ty, fields));
        }
        self.add_signatures(id, line, None, modules::CANVAS.lines());
    }
    pub(super) fn add_io(&mut self, module: &str, id: usize, line: usize) {
        if let Some(owner) = modules::io_type(module) {
            let name = format!("#{id}:{owner}");
            let ty = Type::declared(&name);
            writeln!(self.globals, "using {}=IO::{owner};", ty.native()).unwrap();
            self.records.insert(name, Record::builtin(ty, vec![]));
        }
        self.add_signatures(id, line, Some(&module[4..]), modules::io_rows(module));
    }
    fn add_signatures(
        &mut self,
        id: usize,
        line: usize,
        module: Option<&str>,
        rows: impl Iterator<Item = &'static str>,
    ) {
        fn lookup_type(name: &str, id: usize) -> Type {
            if let Some(item) = name.strip_prefix("list[").and_then(|s| s.strip_suffix(']')) {
                return crate::value::Kind::List(lookup_type(item, id))
                    .intern()
                    .unwrap();
            }
            Type::named(name).unwrap_or_else(|| Type::declared(&format!("#{id}:{name}")))
        }
        let lookup = |name: &str| lookup_type(name, id);
        for row in rows {
            let (name, rest) = row.split_once('(').unwrap();
            let (params, out) = rest.split_once(") ").unwrap();
            let mut args: Vec<Param> = params
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| {
                    let (key, spec) = s.split_once(':').unwrap();
                    let mut parts = spec.split('=');
                    let ty = lookup(parts.next().unwrap());
                    let default = parts.next().map(|n| match n {
                        "nan" => Value::runtime(ty, "NAN".into()),
                        "comma" => Value::text(",".into(), Type::Str),
                        "smooth" | "r" => Value::text(n.into(), Type::Str),
                        "false" => Value::boolean(false),
                        _ => Value::number(n).unwrap().cast(ty).unwrap(),
                    });
                    Param {
                        name: key.into(),
                        ty,
                        default,
                    }
                })
                .collect();
            let native = if let Some((class, method)) = name.split_once('.') {
                args.insert(
                    0,
                    Param {
                        name: "self".into(),
                        ty: lookup(class),
                        default: None,
                    },
                );
                format!("obj_{method}")
            } else {
                name.to_owned()
            };
            self.functions.push(Function {
                name: format!("#{id}:{name}"),
                line,
                args,
                result: if out == "void" {
                    Output::Void
                } else {
                    Output::Typed(lookup(out))
                },
                factory: Some(match module {
                    None => format!("Canvas::{native}"),
                    Some(prefix) => format!("IO::{prefix}_{}", name.replace('.', "_")),
                }),
                indent: 0,
                mutating: false,
            });
        }
    }
    pub(super) fn callback_line(&self, name: &str) -> Option<usize> {
        self.candidates(name)
            .find(|f| {
                f.factory.is_none()
                    && f.args.is_empty()
                    && f.result == Output::Void
                    && f.name != "main"
            })
            .map(|f| f.line)
    }
    pub(super) fn add_math(&mut self, id: usize, line: usize) {
        for name in modules::MATH_FNS {
            self.functions.push(Function {
                name: format!("#{id}:{name}"),
                line,
                indent: 0,
                mutating: false,
                args: vec![Param {
                    name: "x".into(),
                    ty: Type::F(64),
                    default: None,
                }],
                result: Output::Typed(Type::F(64)),
                factory: Some(format!("std::{name}")),
            })
        }
    }
    fn header(&mut self) -> Result<Function, String> {
        let indent = self.indent.unwrap();
        let method = self
            .records
            .values()
            .find(|d| d.methods.contains(&self.line))
            .map(|d| d.ty);
        let mutating = method.is_some() && self.token("mut");
        self.space();
        let operator = method.is_some() && self.token("operator");
        if method.is_some() && !operator && !self.token("func") {
            return Err(self.error("Ожидается func"));
        }
        self.space();
        let mut name = if operator {
            ["**", "+", "-", "*", "/", "%"]
                .into_iter()
                .find(|op| self.token(op))
                .ok_or_else(|| self.error("Ожидается арифметический оператор"))?
                .to_owned()
        } else {
            if method.is_some() {
                self.name()?
            } else {
                self.declared()?
            }
        };
        if reserved(&name) || self.records.contains_key(&name) {
            return Err(self.error("Зарезервированное имя функции"));
        }
        self.expect('(')?;
        self.space();
        let mut args: Vec<Param> = Vec::new();
        if let Some(ty) = method {
            name = format!("{}.{name}", ty.label());
            args.push(Param {
                name: "self".into(),
                ty,
                default: None,
            });
        }
        while !self.eat(')') {
            let id = self.name()?;
            if reserved(&id) || args.iter().any(|p| p.name == id) {
                return Err(self.error("Недопустимый или повторный параметр"));
            }
            self.expect(':')?;
            let ty = self.type_name(0)?;
            self.space();
            let default = if self.eat('=') {
                let v = self.expr(0, 0)?;
                if !v.constant {
                    return Err(self.error("Ожидается константное значение по умолчанию"));
                }
                Some(v.cast(ty).map_err(|e| self.error(&e))?)
            } else {
                if args.last().is_some_and(|p| p.default.is_some()) {
                    return Err(self.error("Обязательный параметр после необязательного"));
                }
                None
            };
            args.push(Param {
                name: id,
                ty,
                default,
            });
            if !self.eat(',') {
                self.expect(')')?;
                break;
            }
            self.space();
        }
        self.space();
        let result = if self.token("->") {
            self.space();
            if self.token("void") {
                Output::Void
            } else {
                Output::Typed(self.type_name(0)?)
            }
        } else {
            Output::Infer
        };
        self.space();
        if !matches!(self.peek(), ':' | '=') {
            return Err(self.error("После сигнатуры требуется : или ="));
        }
        if name == "main" && (!args.is_empty() || matches!(result, Output::Typed(_))) {
            return Err(
                self.error("В этой версии ожидается func main() без параметров и результата")
            );
        }
        if operator && (args.len() != 2 || mutating) {
            return Err(self.error("Оператор требует один параметр"));
        }
        Ok(Function {
            factory: None,
            indent,
            mutating,
            name,
            line: self.line,
            args,
            result,
        })
    }

    pub(super) fn skip_line(&mut self) -> Result<(), String> {
        loop {
            let c = self.peek();
            if c == '\n' || self.chars.clone().take(2).eq("//".chars()) {
                break;
            }
            let raw = c == 'r' && self.chars.clone().nth(1) == Some('"');
            if raw {
                self.next();
            }
            let c = self.peek();
            if self.token("\"\"\"") {
                while !self.token("\"\"\"") {
                    if !raw {
                        self.eat('\\');
                    }
                    if self.next().is_none() {
                        return Err(self.error("Строка не закрыта"));
                    }
                }
            } else if self.token("/*") {
                while !self.token("*/") {
                    if self.next().is_none() {
                        return Err(self.error("Комментарий не закрыт"));
                    }
                }
            } else {
                self.next();
                if c == '"' || c == '\'' {
                    while self.peek() != '\n' {
                        if self.eat(c) {
                            break;
                        }
                        if !raw && self.eat('\\') && self.peek() == '\n' {
                            break;
                        }
                        self.next();
                    }
                }
            }
        }
        self.advance(true)
    }

    pub(super) fn candidates(&self, name: &str) -> impl Iterator<Item = &Function> + use<'_, 'a> {
        self.overloads
            .get(name)
            .into_iter()
            .flatten()
            .map(|&i| &self.functions[i])
    }
    pub(super) fn index(&mut self, source: &'a str) -> Result<(), String> {
        if source.contains("struct") || source.contains("enum") {
            self.index_records(source)?;
        }
        for (id, f) in self.functions.iter().enumerate() {
            self.overloads.entry(f.name.clone()).or_default().push(id);
        }
        let mut scan = Parser::new(source, &|_, _, _| {});
        scan.modules = self.modules;
        scan.records = self.records.clone();
        scan.advance(false)?;
        let mut inferred = vec![];
        while let Some(indent) = scan.indent {
            if indent == 0 && scan.token("const") {
                scan.statement("const".into(), 0)?;
                continue;
            }
            if (indent == 0 && scan.token("func"))
                || scan
                    .records
                    .values()
                    .any(|r| r.methods.contains(&scan.line))
            {
                let f = scan.header()?;
                if self.candidates(&f.name).any(|other| {
                    other
                        .args
                        .iter()
                        .map(|p| p.ty)
                        .eq(f.args.iter().map(|p| p.ty))
                }) {
                    return Err(scan.error("Повторная сигнатура функции"));
                }
                if f.name == "main" {
                    self.entry = Some(f.line)
                }
                if f.result == Output::Infer {
                    inferred.push((self.functions.len(), scan.chars.clone(), scan.column))
                }
                self.definitions.insert(f.line, self.functions.len());
                self.overloads
                    .entry(f.name.clone())
                    .or_default()
                    .push(self.functions.len());
                self.functions.push(f);
            }
            scan.skip_line()?;
        }
        if self.functions.is_empty() {
            return Ok(());
        }
        self.dynamic = true;
        // Resolve inferred forward references without executing any function.
        // Unresolved cycles get a source diagnostic in the definitive pass.
        while !inferred.is_empty() {
            // Alternate direction so long chains resolve in dependency order.
            inferred.reverse();
            let before = inferred.len();
            inferred.retain(|(id, cursor, col)| {
                let mut trial = Parser::new(source, &|_, _, _| {});
                trial.modules = self.modules;
                trial.has_shorthand = self.has_shorthand;
                trial.functions = std::mem::take(&mut self.functions);
                trial.definitions = std::mem::take(&mut self.definitions);
                trial.overloads = std::mem::take(&mut self.overloads);
                trial.env = scan.env.clone();
                trial.records = std::mem::take(&mut self.records);
                trial.dynamic = true;
                trial.chars = cursor.clone();
                trial.line = trial.functions[*id].line;
                trial.column = *col;
                trial.indent = Some(trial.functions[*id].indent);
                let unresolved = trial.body(*id).is_err();
                self.records = trial.records;
                self.functions = trial.functions;
                self.definitions = trial.definitions;
                self.overloads = trial.overloads;
                if unresolved {
                    self.functions[*id].result = Output::Infer
                }
                unresolved
            });
            if inferred.len() == before {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn definition(&mut self) -> Result<(), String> {
        let id = *self
            .definitions
            .get(&self.line)
            .ok_or_else(|| self.error("Неизвестная сигнатура"))?;
        self.header()?;
        self.body(id)
    }
    fn body(&mut self, id: usize) -> Result<(), String> {
        let outer = self.env.clone();
        let outer_narrow = std::mem::take(&mut self.narrow);
        let main = std::mem::take(&mut self.cpp);
        self.current = Some(id);
        let f = self.functions[id].clone();
        for (i, p) in f.args.iter().enumerate() {
            let slot = format!("p{i}");
            if self.env.contains_key(&p.name) {
                self.warning(&p.name)
            }
            self.env.insert(
                p.name.clone(),
                Binding {
                    depth: 1,
                    value: Some(Value::runtime(p.ty, slot.clone())),
                    slot,
                    ty: p.ty,
                    mutable: i == 0 && f.mutating,
                },
            );
        }
        let first_call = self.calls.len();
        self.cpp.push_str("{\n");
        if self.eat('=') {
            let v = self.return_expr()?;
            self.emit_return(Some(v))?;
            self.advance(true)?;
            self.exits = true;
        } else {
            self.suite(f.indent, 0)?;
        }
        let result = &mut self.functions[id].result;
        if *result == Output::Infer {
            *result = Output::Void
        }
        if matches!(result, Output::Typed(_)) && (!self.exits || f.name == "main") {
            return Err(format!(
                "{}:1: E0001 · {}",
                f.line,
                if f.name == "main" {
                    "main не должна возвращать значение"
                } else {
                    "Не все пути функции возвращают значение"
                }
            ));
        }
        if let Output::Typed(ty) = self.functions[id].result {
            (self.report)(f.line, &f.name, ty)
        }
        // Leaf functions and generated aggregate constructors cannot recurse.
        // Keep the thread-local guard on every possible recursive call chain.
        if self.calls[first_call..]
            .iter()
            .any(|(_, _, line)| self.definitions.contains_key(line))
        {
            self.cpp.insert_str(1, "CallDepth guard;");
        }
        let proto = self.functions[id].prototype();
        let mut handler = String::new();
        if self.cpp.contains("cel_take(") || self.cpp.contains("cel_attempt(") {
            if let Output::Typed(t) = self.functions[id].result {
                handler = match t.kind() {
                    Some(crate::value::Kind::Maybe(_)) => "catch(cel_none&){return {};}".into(),
                    Some(crate::value::Kind::ResultOf(_, e)) => format!(
                        "catch(cel_propagate<{}>& p){{return {}::err(std::move(p.error));}}",
                        e.native(),
                        t.native()
                    ),
                    _ => String::new(),
                }
            }
        }
        self.cpp.insert_str(1, "try{");
        write!(
            self.cpp,
            "}}{handler}catch(cel_failure& e){{e.trace+=\"\\n  at {} (line {})\";throw;}}",
            f.name, f.line
        )
        .unwrap();
        let group = self
            .modules
            .map_or(0, |m| m.scopes.partition_point(|s| s.start < f.line));
        writeln!(self.defs, "// CELER_UNIT {group}\n{proto} {} }}", self.cpp).unwrap();
        self.cpp = main;
        self.narrow = outer_narrow;
        self.env = outer;
        self.current = None;
        self.exits = false;
        Ok(())
    }

    pub(super) fn return_expr(&mut self) -> Result<Value, String> {
        if let Some(id) = self.current {
            if let Output::Typed(t) = self.functions[id].result {
                self.expected = Some(t);
            }
        }
        self.values()
    }

    pub(super) fn emit_return(&mut self, v: Option<Value>) -> Result<(), String> {
        let id = self
            .current
            .ok_or_else(|| self.error("return вне функции"))?;
        let result = &mut self.functions[id].result;
        if *result == Output::Infer {
            *result = v.as_ref().map_or(Output::Void, |v| Output::Typed(v.ty))
        }
        match (*result, v) {
            (Output::Void, None) => self.cpp.push_str("return;\n"),
            (Output::Typed(t), Some(v)) => {
                let v = v.cast(t).map_err(|e| self.error(&e))?;
                writeln!(self.cpp, "return {};", v.emit()).unwrap();
            }
            _ => return Err(self.error("Значение return не соответствует результату функции")),
        }
        Ok(())
    }
    pub(super) fn call(&mut self, name: &str, depth: u32) -> Result<(Output, String), String> {
        self.call_on(name, depth, None)
    }
    pub(super) fn call_on(
        &mut self,
        name: &str,
        depth: u32,
        receiver: Option<Value>,
    ) -> Result<(Output, String), String> {
        if depth > 96 {
            return Err(self.error("Слишком глубокая вложенность вызовов"));
        }
        if name == "main" || self.env.contains_key(name) {
            return Err(self.error("Недопустимый вызов функции"));
        }
        let column = self.column;
        self.expect('(')?;
        self.space();
        self.inner_space();
        let mut args = vec![];
        if let Some(v) = receiver {
            args.push((None, v))
        }
        let mut named = false;
        while !self.eat(')') {
            let mut label = None;
            if self.peek().is_alphabetic() || self.peek() == '_' {
                let saved = (self.chars.clone(), self.column);
                let id = self.name()?;
                self.space();
                if self.eat('=') && self.peek() != '=' {
                    label = Some(id);
                    named = true;
                } else {
                    (self.chars, self.column) = saved
                }
            }
            if named && label.is_none() {
                return Err(self.error("После именованного аргумента укажите имя"));
            }
            // A literal can use the parameter type if all candidates agree.
            let expected = {
                let mut hints = self
                    .candidates(name)
                    .filter_map(|f| {
                        if let Some(ref id) = label {
                            f.args.iter().find(|p| p.name == *id)
                        } else {
                            f.args.get(args.len())
                        }
                    })
                    .map(|p| p.ty);
                hints.next().filter(|t| hints.all(|v| v == *t))
            };
            self.expected = expected;
            args.push((label, self.expr(0, depth + 1)?));
            self.inner_space();
            if !self.eat(',') {
                self.expect(')')?;
                break;
            }
            self.inner_space();
        }
        self.resolve(name, &args, column)
    }
    pub(super) fn resolve(
        &mut self,
        name: &str,
        args: &[(Option<String>, Value)],
        column: usize,
    ) -> Result<(Output, String), String> {
        if !self.candidates(name).any(|_| true) {
            if name.starts_with('#') && name.ends_with(":mouse_position") && args.is_empty() {
                return Ok((
                    Output::Typed(crate::math::ty("vec2")),
                    "cel_nm::vec2(Canvas::mouse_x(),Canvas::mouse_y())".into(),
                ));
            }
            if let Some(v) = self.math_call(name, args)? {
                if args.iter().any(|(k, _)| k.is_some()) {
                    return Err(self.error("Use positional math arguments"));
                }
                return Ok(v);
            }
        }
        if name.starts_with('#')
            && matches!(
                name.split_once(':').map(|p| p.1),
                Some(
                    "circle"
                        | "Circle"
                        | "rect"
                        | "Rect"
                        | "square"
                        | "Square"
                        | "cube"
                        | "Cube"
                        | "box"
                        | "image"
                        | "mesh"
                        | "text"
                        | "line"
                        | "Line"
                        | "camera"
                )
            )
            && self.candidates(name).any(|f| {
                f.factory
                    .as_deref()
                    .is_some_and(|c| c.starts_with("Canvas::"))
            })
            && args
                .iter()
                .any(|(_, v)| matches!(crate::math::name(v.ty).as_deref(), Some("vec2" | "vec3")))
        {
            let mut setup = String::new();
            let mut flat = vec![];
            for (i, (key, v)) in args.iter().enumerate() {
                write!(setup, "auto nm{i}={};", v.emit()).unwrap();
                if let Some(n @ ("vec2" | "vec3")) = crate::math::name(v.ty).as_deref() {
                    for j in 0..if n == "vec2" { 2 } else { 3 } {
                        flat.push((None, Value::runtime(Type::F(64), format!("nm{i}[{j}]"))))
                    }
                } else {
                    flat.push((key.clone(), Value::runtime(v.ty, format!("nm{i}"))))
                }
            }
            let (t, code) = self.resolve(name, &flat, column)?;
            return Ok((t, format!("([&](){{{setup}return {code};}}())")));
        }
        let mut options = vec![];
        let mut found = false;
        for f in self.candidates(name) {
            found = true;
            if let Some((score, call)) = f.bind(args) {
                options.push((score, f.result, call, f.line))
            }
        }
        options.sort_by_key(|o| o.0);
        if !found || options.is_empty() {
            let message = if found {
                format!("Неверные аргументы функции {name}")
            } else {
                format!("Неизвестная функция {name}")
            };
            let mut error = self.error_at(&message, column);
            if found {
                let actual = args
                    .iter()
                    .map(|(_, v)| v.ty.label())
                    .collect::<Vec<_>>()
                    .join(", ");
                let expected = self
                    .candidates(name)
                    .take(4)
                    .map(|f| {
                        let params = f
                            .args
                            .iter()
                            .map(|p| {
                                format!(
                                    "{}: {}{}",
                                    p.name,
                                    p.ty.label(),
                                    if p.default.is_some() { " = …" } else { "" }
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        format!("{name}({params})")
                    })
                    .collect::<Vec<_>>()
                    .join(" / ");
                write!(error, "\n@note\tПолучено ({actual}). Ожидается {expected}").unwrap()
            }
            return Err(error);
        }
        if options.len() > 1 && options[0].0 == options[1].0 {
            return Err(self.error("Неоднозначный вызов"));
        }
        let (_, result, code, line) = options.remove(0);
        if self.definitions.contains_key(&line) && !self.narrow.is_empty() {
            for b in self.env.values().filter(|b| b.depth == 0 && b.mutable) {
                self.narrow.remove(&b.slot);
            }
        }
        self.calls.push((self.line, column, line));
        if result == Output::Infer {
            return Err(self.error(&format!("Укажите тип результата {name} через ->")));
        }
        Ok((result, code))
    }
    pub(super) fn finish(&mut self) {
        for f in &self.functions {
            if f.factory.is_some() {
                continue;
            }
            writeln!(self.globals, "{};", f.prototype()).unwrap();
        }
        self.globals.push_str(&self.defs);
        self.globals.push_str("// CELER_ENTRY\n");
        if let Some(line) = self.entry {
            writeln!(self.cpp, "fn{line}();").unwrap()
        }
    }
    pub(super) fn warning(&mut self, name: &str) {
        self.warnings.push(format!(
            "{}:{}: W0001 · Имя {name} затеняет внешнее объявление",
            self.line, self.column
        ));
    }
}
