// Nominal types. Generated names use numeric IDs, never user identifiers.
use super::*;

#[derive(Clone)]
pub(super) struct Field {
    pub name: String,
    pub ty: Type,
    pub default: Option<Value>,
    pub(super) mutable: bool,
}
#[derive(Clone)]
pub(super) struct Variant {
    pub name: String,
    fields: Vec<Field>,
    line: usize,
}
#[derive(Clone)]
pub(super) struct Record {
    pub ty: Type,
    pub enumeration: bool,
    pub variants: Vec<Variant>,
    pub methods: HashSet<usize>,
    fields: Vec<Field>,
    line: usize,
}
fn joined(fields: &[Field], f: impl Fn(usize, &Field) -> String) -> String {
    fields
        .iter()
        .enumerate()
        .map(|(i, x)| f(i, x))
        .collect::<Vec<_>>()
        .join(",")
}
impl Record {
    pub(super) fn builtin(ty: Type, fields: Vec<Field>) -> Self {
        Self {
            ty,
            fields,
            line: 0,
            methods: HashSet::new(),
            enumeration: false,
            variants: vec![],
        }
    }
    pub(super) fn plain(&self) -> bool {
        if self.line == 0 {
            return false;
        }
        !self.payload()
            && self
                .fields
                .iter()
                .all(|f| matches!(f.ty, Type::I(_) | Type::U(_) | Type::F(_) | Type::Bool))
    }
    fn payload(&self) -> bool {
        self.variants.iter().any(|v| !v.fields.is_empty())
    }
    fn code(&self) -> String {
        let t = self.ty.native();
        let name = modules::clean(&self.ty.label());
        let mut out = format!("struct {t}{{\n");
        if self.enumeration {
            if self.payload() {
                let rows = self
                    .variants
                    .iter()
                    .map(|v| format!("std::tuple<{}>", joined(&v.fields, |_, f| f.ty.native())))
                    .collect::<Vec<_>>()
                    .join(",");
                writeln!(
                    out,
                    "std::variant<{rows}> data;size_t tag()const{{return data.index();}}"
                )
                .unwrap()
            } else {
                let tag = match self.variants.len() {
                    0..=256 => "u8",
                    257..=65536 => "u16",
                    _ => "u32",
                };
                writeln!(out, "{tag} data{{}};size_t tag()const{{return data;}}").unwrap()
            }
            for (i, v) in self.variants.iter().enumerate() {
                let params = joined(&v.fields, |j, f| format!("{} a{j}", f.ty.native()));
                let args = joined(&v.fields, |j, _| format!("std::move(a{j})"));
                let data = if self.payload() {
                    let comma = if args.is_empty() { "" } else { "," };
                    format!("decltype(data)(std::in_place_index<{i}>{comma}{args})")
                } else {
                    i.to_string()
                };
                writeln!(out, "static {t} make{i}({params}){{return {t}{{{data}}};}}").unwrap();
            }
            writeln!(
                out,
                "bool operator==(const {t}& rhs)const{{return data==rhs.data;}}"
            )
            .unwrap();
            out.push_str("str show()const{switch(tag()){");
            for (i, v) in self.variants.iter().enumerate() {
                write!(out, "case {i}:return str(\"{name}.{}\")", v.name).unwrap();
                if !v.fields.is_empty() {
                    out.push_str("+\"(\"");
                    for j in 0..v.fields.len() {
                        if j != 0 {
                            out.push_str("+\", \"")
                        }
                        write!(out, "+cel_show(std::get<{j}>(std::get<{i}>(data)))").unwrap()
                    }
                    out.push_str("+\")\"")
                }
                out.push(';');
            }
            out.push_str("default:fail(\"Invalid enum tag\");}}");
        } else {
            for (i, f) in self.fields.iter().enumerate() {
                writeln!(out, "{} f{i}{{}};", f.ty.native()).unwrap();
            }
            let params = joined(&self.fields, |i, f| format!("{} a{i}", f.ty.native()));
            let args = joined(&self.fields, |i, _| format!("std::move(a{i})"));
            writeln!(out, "static {t} make({params}){{return {t}{{{args}}};}}").unwrap();
            write!(out, "bool operator==(const {t}& rhs)const{{return true").unwrap();
            for i in 0..self.fields.len() {
                write!(out, "&&f{i}==rhs.f{i}").unwrap()
            }
            write!(out, ";}}str show()const{{return str(\"{name}(\")").unwrap();
            for (i, f) in self.fields.iter().enumerate() {
                let sep = if i > 0 { ", " } else { "" };
                write!(out, "+\"{sep}{}: \"+cel_show(f{i})", f.name).unwrap()
            }
            out.push_str("+\")\";}");
        }
        writeln!(
            out,
            "bool operator!=(const {t}& rhs)const{{return !(*this==rhs);}}}};"
        )
        .unwrap();
        out
    }
}

impl<'a> Parser<'a> {
    fn field(&mut self, mutable: bool, others: &[Field]) -> Result<Field, String> {
        let name = self.name()?;
        if reserved(&name) || name == "self" || others.iter().any(|f| f.name == name) {
            return Err(self.error("Недопустимое или повторное поле"));
        }
        self.expect(':')?;
        let ty = self.type_name(0)?;
        let default = if self.eat('=') {
            let v = self.typed_expr(Some(ty), 0)?;
            if !v.constant {
                return Err(self.error("Значение поля по умолчанию должно быть константой"));
            }
            Some(v)
        } else {
            None
        };
        Ok(Field {
            name,
            ty,
            default,
            mutable,
        })
    }
    pub(super) fn index_records(&mut self, source: &'a str) -> Result<(), String> {
        let mut s = Parser::new(source, &|_, _, _| {});
        s.modules = self.modules;
        s.records = self.records.clone();
        s.advance(false)?;
        while let Some(indent) = s.indent {
            if indent == 0 && s.token("const") {
                s.statement("const".into(), 0)?;
                continue;
            }
            let enumeration = indent == 0 && s.token("enum");
            if !enumeration && (indent != 0 || !s.token("struct")) {
                s.skip_line()?;
                continue;
            }
            let line = s.line;
            let name = s.declared()?;
            if reserved(&name)
                || name == "self"
                || s.records.contains_key(&name)
                || s.env.contains_key(&name)
            {
                return Err(s.error("Недопустимое или повторное имя типа"));
            }
            let ty = Type::declared(&name);
            let mut d = Record {
                ty,
                line,
                enumeration,
                fields: vec![],
                methods: HashSet::new(),
                variants: vec![],
            };
            s.expect(':')?;
            s.advance(true)?;
            let level = s
                .indent
                .filter(|n| *n > 0)
                .ok_or_else(|| s.error("Ожидается тело типа"))?;
            while s.indent == Some(level) {
                let line = s.line;
                if enumeration {
                    let variant = s.name()?;
                    if reserved(&variant) || d.variants.iter().any(|v| v.name == variant) {
                        return Err(s.error("Недопустимый или повторный вариант enum"));
                    }
                    let mut fields = vec![];
                    s.space();
                    if s.eat('(') {
                        loop {
                            fields.push(s.field(false, &fields)?);
                            if !s.eat(',') {
                                break;
                            }
                        }
                        s.expect(')')?;
                    }
                    d.variants.push(Variant {
                        name: variant,
                        line,
                        fields,
                    });
                } else if s.token("func") || s.token("mut") || s.token("operator") {
                    d.methods.insert(line);
                    s.skip_line()?;
                    while s.indent.is_some_and(|i| i > level) {
                        s.skip_line()?;
                    }
                    continue;
                } else {
                    let mutable = s.token("var");
                    if !mutable && !s.token("let") {
                        return Err(s.error("Ожидается var, let, func или mut func"));
                    }
                    d.fields.push(s.field(mutable, &d.fields)?);
                }
                s.advance(true)?;
            }
            if s.indent.is_some_and(|n| n != 0) {
                return Err(s.error("Неверный отступ в объявлении типа"));
            }
            self.globals.push_str(&d.code());
            if enumeration {
                for (i, v) in d.variants.iter().enumerate() {
                    self.functions.push(Function::factory(
                        format!("{name}.{}", v.name),
                        v.line,
                        ty,
                        &v.fields,
                        format!("{}::make{i}", ty.native()),
                    ))
                }
            } else {
                self.functions.push(Function::factory(
                    name.clone(),
                    line,
                    ty,
                    &d.fields,
                    format!("{}::make", ty.native()),
                ))
            }
            s.records.insert(name, d);
        }
        self.records = s.records;
        Ok(())
    }
    pub(super) fn record_body(&mut self) -> Result<(), String> {
        let name = self.declared()?;
        let d = self
            .records
            .get(&name)
            .filter(|r| r.line == self.line)
            .ok_or_else(|| self.error("Неизвестный тип"))?
            .clone();
        self.expect(':')?;
        self.advance(true)?;
        while self.indent.is_some_and(|n| n > 0) {
            if d.methods.contains(&self.line) {
                self.definition()?
            } else {
                self.skip_line()?
            }
        }
        Ok(())
    }
    pub(super) fn enum_value(&mut self, name: &str, depth: u32) -> Result<Value, String> {
        let variant = self.name()?;
        let id = format!("{name}.{variant}");
        self.space();
        if self.peek() != '(' {
            let d = &self.records[name];
            let (i, v) = d
                .variants
                .iter()
                .enumerate()
                .find(|(_, v)| v.name == variant)
                .ok_or_else(|| self.error("Неизвестный вариант enum"))?;
            if v.fields.is_empty() {
                let mut value = Value::runtime(d.ty, format!("{}::make{i}()", d.ty.native()));
                value.constant = !d.payload();
                self.calls.push((self.line, self.column, v.line));
                return Ok(value);
            }
        }
        let (result, code) = if self.peek() == '(' {
            self.call(&id, depth)?
        } else {
            self.resolve(&id, &[], self.column)?
        };
        self.typed_call(result, code)
    }
    fn typed_call(&self, result: Output, code: String) -> Result<Value, String> {
        if let Output::Typed(t) = result {
            Ok(Value::runtime(t, code))
        } else {
            Err(self.error("Метод не возвращает значение"))
        }
    }
    pub(super) fn operator(
        &mut self,
        left: Value,
        op: &str,
        right: Value,
    ) -> Result<Value, String> {
        let name = format!("{}.{op}", left.ty.label());
        let (result, code) = self.resolve(&name, &[(None, left), (None, right)], self.column)?;
        self.typed_call(result, code)
    }
    fn access(&self, ty: Type, name: &str) -> Result<(usize, Field), String> {
        self.records
            .get(&ty.label())
            .and_then(|d| d.fields.iter().enumerate().find(|(_, f)| f.name == name))
            .map(|(i, f)| (i, f.clone()))
            .ok_or_else(|| {
                let mut msg = self.error(&format!("У {} нет поля {name}", ty.label()));
                if let Some(d) = self.records.get(&ty.label()) {
                    if let Some(field) = crate::diagnostics::suggestion(
                        name,
                        d.fields.iter().map(|f| f.name.as_str()),
                    ) {
                        write!(msg, "\n@replace\t{field}").unwrap()
                    }
                }
                msg
            })
    }
    pub(super) fn read_member(&mut self, v: Value, depth: u32) -> Result<Value, String> {
        let at = self.column;
        let name = self.name()?;
        self.space();
        use crate::value::Kind::*;
        if crate::math::name(v.ty).is_some() {
            return self.math_member(v, &name, depth);
        }
        if name == "position"
            && self
                .records
                .get(&v.ty.label())
                .is_some_and(|d| d.line == 0 && d.fields.iter().any(|f| f.name == "x"))
        {
            return Ok(Value::runtime(
                crate::math::ty("vec2"),
                format!(
                    "([&](){{auto& p=Canvas::node({});return cel_nm::vec2(p.x,p.y);}}())",
                    v.emit()
                ),
            ));
        }
        if v.ty == Type::Str {
            return self.string_method(v, &name, depth, true);
        }
        if let Some(List(t)) = v.ty.group() {
            return self.list_method(v, t, &name, depth);
        }
        let builtin = match (v.ty.kind(), name.as_str()) {
            (Some(Maybe(t) | ResultOf(t, _)), "unwrap") => Some((t, "get()")),
            (Some(Maybe(_)), "is_some") | (Some(ResultOf(..)), "is_ok") => {
                Some((Type::Bool, "has()"))
            }
            (Some(Maybe(_)), "is_none") | (Some(ResultOf(..)), "is_err") => {
                Some((Type::Bool, "has()==false"))
            }
            (Some(ResultOf(_, e)), "error" | "unwrap_err") => Some((e, "error()")),
            (Some(Error), "message" | "kind") => {
                return Ok(Value::runtime(Type::Str, format!("{}.{name}", v.emit())))
            }
            (Some(Maybe(_)), _) => {
                return Err(format!(
                    "{}:{at}: E0001 · Check for null or use ?.\n@width\t1\n@replace\t?.",
                    self.line
                ))
            }
            _ => None,
        };
        if let Some((t, m)) = builtin {
            self.expect('(')?;
            self.expect(')')?;
            return Ok(Value::runtime(t, format!("({}.{m})", v.emit())));
        }
        if self.peek() == '(' {
            let id = format!("{}.{name}", v.ty.label());
            if self.candidates(&id).any(|f| f.mutating) {
                return Err(self.error("Вызов mut func требует изменяемую переменную"));
            }
            let (result, code) = self.call_on(&id, depth, Some(v))?;
            return self.typed_call(result, code);
        }
        let (i, f) = self.access(v.ty, &name)?;
        let expr = if self.records[&v.ty.label()].line == 0 {
            format!("Canvas::node({}).{}", v.emit(), f.name)
        } else {
            format!("{}.f{i}", v.emit())
        };
        Ok(Value::runtime(f.ty, expr))
    }
    pub(super) fn write_member(&mut self, head: &str) -> Result<(), String> {
        let b = self.env[head].clone();
        if b.value.is_none() {
            return Err(self.error("Переменная не инициализирована"));
        }
        let mut ty = b.ty;
        let mut slot = b.slot;
        let mut mutable = b.mutable;
        if b.depth == 0 && self.current.is_some() {
            writeln!(self.cpp, "load_global(ready{slot},{slot});").unwrap()
        }
        while self.eat('.') {
            let name = self.name()?;
            self.space();
            if self.peek() == '(' {
                if name == "onClick"
                    && ty.label().ends_with(":Button")
                    && self.records.get(&ty.label()).is_some_and(|r| r.line == 0)
                {
                    self.expect('(')?;
                    let callback = self.reference()?;
                    self.expect(')')?;
                    let line = self.callback_line(&callback).ok_or_else(|| {
                        self.error("onClick requires func handler() with no return value")
                    })?;
                    writeln!(self.cpp, "Canvas::onClick({slot},fn{line});").unwrap();
                    return Ok(());
                }
                let id = format!("{}.{name}", ty.label());
                if !mutable && self.candidates(&id).any(|f| f.mutating) {
                    return Err(self.error("Метод mut требует var"));
                }
                let (_, code) = self.call_on(&id, 0, Some(Value::runtime(ty, slot)))?;
                writeln!(self.cpp, "{code};").unwrap();
                return Ok(());
            }
            if let Some(id) = crate::math::name(ty) {
                if id == "color" && name.len() == 1 && "rgba".contains(name.as_str()) {
                    slot += &format!(".{name}");
                    ty = Type::F(64);
                    continue;
                }
                if crate::math::builtin(&id) && id.contains("vec") && name.len() == 1 {
                    if let Some(k) =
                        "xyzw"[..(id.as_bytes().last().unwrap() - 48) as usize].find(&name)
                    {
                        slot += &format!("[{k}]");
                        ty = if id.starts_with('i') {
                            Type::I(64)
                        } else {
                            Type::F(64)
                        };
                        continue;
                    }
                }
                return Err(self.error("Invalid math field"));
            }
            if name == "position"
                && mutable
                && self
                    .records
                    .get(&ty.label())
                    .is_some_and(|d| d.line == 0 && d.fields.iter().any(|f| f.name == "x"))
            {
                let op = ["+=", "-=", "="]
                    .into_iter()
                    .find(|o| self.token(o))
                    .ok_or_else(|| self.error("Expected position assignment"))?;
                let v = self.typed_expr(Some(crate::math::ty("vec2")), 0)?;
                writeln!(
                    self.cpp,
                    "{{auto p={};auto& n=Canvas::node({slot});n.x{op}p[0];n.y{op}p[1];}}",
                    v.emit()
                )
                .unwrap();
                return Ok(());
            }
            let (i, f) = self.access(ty, &name)?;
            mutable &= f.mutable;
            if self.records[&ty.label()].line == 0 {
                slot = format!("Canvas::node({slot}).{}", f.name)
            } else {
                write!(slot, ".f{i}").unwrap();
            }
            ty = f.ty;
        }
        if !mutable {
            return Err(self.error("Поле доступно только для чтения"));
        }
        let op = ["**=", "div=", "+=", "-=", "*=", "/=", "%=", "++", "--", "="]
            .into_iter()
            .find(|op| self.token(op))
            .ok_or_else(|| self.error("Ожидается присваивание"))?;
        let result = if op == "=" {
            self.typed_expr(Some(ty), 0)?
        } else {
            let rhs = if matches!(op, "++" | "--") {
                Value::number("1")?
            } else {
                self.expr(0, 0)?
            };
            Value::runtime(ty, slot.clone())
                .binary(&op[..op.len() - 1], &rhs)
                .and_then(|v| v.cast(ty))
                .map_err(|e| self.error(&e))?
        };
        writeln!(self.cpp, "{slot}={};", result.emit()).unwrap();
        Ok(())
    }

    pub(super) fn variant_pattern(
        &mut self,
        d: &Record,
        slot: &str,
        depth: u32,
        seen: &mut HashSet<String>,
        tests: &mut Vec<String>,
    ) -> Result<(), String> {
        loop {
            if self.reference()? != d.ty.label() {
                return Err(self.error("Ожидается вариант соответствующего enum"));
            }
            self.expect('.')?;
            let name = self.name()?;
            let (i, v) = d
                .variants
                .iter()
                .enumerate()
                .find(|(_, v)| v.name == name)
                .ok_or_else(|| self.error("Неизвестный вариант enum"))?;
            if !seen.insert(name) {
                return Err(self.error("Повтор варианта case"));
            }
            tests.push(format!("{slot}.tag()=={i}"));
            self.space();
            if !v.fields.is_empty() {
                if tests.len() != 1 {
                    return Err(self.error("Вариант с данными требует отдельный case"));
                }
                self.expect('(')?;
                let mut locals = HashSet::new();
                for (j, f) in v.fields.iter().enumerate() {
                    if j != 0 {
                        self.expect(',')?
                    }
                    let id = self.name()?;
                    if id == "_" {
                        continue;
                    }
                    if reserved(&id) || id == "self" || !locals.insert(id.clone()) {
                        return Err(self.error("Недопустимое имя в case"));
                    }
                    let path = format!("std::get<{j}>(std::get<{i}>({slot}.data))");
                    self.env.insert(
                        id,
                        Binding {
                            depth: depth + 1,
                            ty: f.ty,
                            value: Some(Value::runtime(f.ty, path.clone())),
                            slot: path,
                            mutable: false,
                        },
                    );
                }
                self.expect(')')?;
                break;
            }
            if !self.eat(',') {
                break;
            }
        }
        Ok(())
    }
}
