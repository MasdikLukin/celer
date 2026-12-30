use super::*;
use crate::value::Kind::{self, *};
use Type::*;

pub(super) enum Source {
    Range(String, bool),
    Items(Value),
}
impl Source {
    pub(super) fn item(&self) -> Type {
        match self {
            Self::Range(..) => I(64),
            Self::Items(v) => v.ty.group().unwrap().item().unwrap(),
        }
    }
    // The caller closes the loop body. Materialize a handle once, never a
    // vector copy. Index iteration also remains safe if an alias reallocates.
    pub(super) fn start(&self, id: &str, slot: &str, reserve: &str) -> String {
        match self{
            Self::Range(code,true)=>format!("auto {id}={code};{reserve}for(i64 {slot}=i64({id}.start);{slot}<i64({id}.stop);++{slot}){{"),
            Self::Range(code,false)=>format!("auto {id}={code};{reserve}for(i128 j{id}={id}.start;{id}.valid(j{id});j{id}+={id}.step){{i64 {slot}=i64(j{id});"),
            Self::Items(v)=>{
                let read=if matches!(v.ty.group(),Some(Dict(..)|Set(_))){"key"}else{"at"};
                let borrow=if matches!(v.ty.group(),Some(Array(..)|Tuple(_))){"&&"}else{""};
                format!("auto{borrow} {id}={};{reserve}for(i64 j{id}=0;j{id}<{id}.size();++j{id}){{auto {slot}={id}.{read}(j{id});",v.emit())
            }
        }
    }
}

impl<'a> Parser<'a> {
    fn compound(&self, k: Kind) -> Result<Type, String> {
        if let Dict(key, _) | Set(key) = k {
            if matches!(key, Group(_) | Named(_) | Any) {
                return Err(self.error("Ключ должен иметь скалярный тип"));
            }
        }
        k.intern().map_err(|e| self.error(&e))
    }
    pub(super) fn type_name(&mut self, depth: u32) -> Result<Type, String> {
        let t = self.type_base(depth)?;
        self.space();
        if self.eat('?') {
            self.space();
            return self.compound(Maybe(t));
        }
        Ok(t)
    }
    fn type_base(&mut self, depth: u32) -> Result<Type, String> {
        if depth > 24 {
            return Err(self.error("Слишком глубокий тип"));
        }
        let id = self.reference()?;
        self.space();
        if let Some(t) = Type::named(&id) {
            return Ok(t);
        }
        if let Some(d) = self.records.get(&id).filter(|_| {
            !matches!(id.as_str(), "Option" | "Result") || self.chars.clone().next() != Some('[')
        }) {
            return Ok(d.ty);
        }
        if crate::math::builtin(&id)
            || crate::math::unit(&id).is_some()
            || crate::math::range(&id).is_some()
        {
            return Ok(crate::math::ty(&id));
        }
        if id == "any" && depth > 0 {
            return Ok(Any);
        }
        if id == "Error" {
            return Error.intern();
        }
        if !matches!(
            id.as_str(),
            "Option" | "Result" | "list" | "set" | "array" | "dict" | "tuple"
        ) {
            return Err(self.error(&format!("Неизвестный тип {id}")));
        }
        self.expect('[')?;
        let t = self.type_name(depth + 1)?;
        let k = match id.as_str() {
            "Option" => Maybe(t),
            "Result" => {
                self.expect(',')?;
                ResultOf(t, self.type_name(depth + 1)?)
            }
            "list" => List(t),
            "set" => Set(t),
            "array" => {
                self.expect(',')?;
                self.space();
                let n = self
                    .number(false)?
                    .known_i64()
                    .filter(|n| *n >= 0)
                    .ok_or_else(|| {
                        self.error("Размер массива должен быть неотрицательным целым")
                    })?;
                Array(t, n as usize)
            }
            "dict" => {
                self.expect(',')?;
                Dict(t, self.type_name(depth + 1)?)
            }
            _ => {
                let mut ts = vec![t];
                while self.eat(',') {
                    ts.push(self.type_name(depth + 1)?)
                }
                Tuple(ts)
            }
        };
        self.expect(']')?;
        self.space();
        self.compound(k)
    }
    pub(super) fn typed_expr(&mut self, ty: Option<Type>, depth: u32) -> Result<Value, String> {
        self.expected = ty;
        self.space();
        let (line, col) = (self.line, self.column);
        let v = self.expr(0, depth)?;
        self.convert(v, ty).map_err(|mut e| {
            if self.line == line && self.column > col {
                write!(e, "\n@width\t{}", self.column - col).unwrap();
            }
            e
        })
    }
    fn convert(&self, v: Value, ty: Option<Type>) -> Result<Value, String> {
        if let Some(t) = ty {
            v.cast(t).map_err(|e| self.error(&e))
        } else {
            Ok(v)
        }
    }
    fn separator(&mut self, close: char) -> Result<bool, String> {
        self.inner_space();
        if self.eat(close) {
            return Ok(false);
        }
        self.expect(',')?;
        self.inner_space();
        Ok(!self.eat(close))
    }
    pub(super) fn inner_space(&mut self) {
        loop {
            self.space();
            if self.token("//") {
                while self.peek() != '\n' {
                    self.next();
                }
            }
            if !self.eat('\n') {
                break;
            }
        }
    }
    pub(super) fn parens(&mut self, depth: u32, expected: Option<Kind>) -> Result<Value, String> {
        self.next();
        self.inner_space();
        let hint = if let Some(Tuple(ts)) = expected {
            ts
        } else {
            vec![]
        };
        let mut args = vec![];
        if !self.eat(')') {
            let first = self.typed_expr(hint.first().copied(), depth + 1)?;
            self.inner_space();
            if self.eat(')') {
                return Ok(first);
            }
            args.push(first);
            while self.separator(')')? {
                args.push(self.typed_expr(hint.get(args.len()).copied(), depth + 1)?)
            }
        }
        self.tuple_value(args)
    }
    pub(super) fn values(&mut self) -> Result<Value, String> {
        let first = self.expr(0, 0)?;
        if self.peek() != ',' {
            return Ok(first);
        }
        let mut args = vec![first];
        while self.eat(',') {
            args.push(self.expr(0, 0)?)
        }
        self.tuple_value(args)
    }
    fn tuple_value(&self, args: Vec<Value>) -> Result<Value, String> {
        let ty = self.compound(Tuple(args.iter().map(|v| v.ty).collect()))?;
        let items = args.iter().map(Value::emit).collect::<Vec<_>>().join(",");
        Ok(Value::runtime(
            ty,
            format!("{}{{{{{items}}}}}", ty.native()),
        ))
    }
    pub(super) fn literal(&mut self, depth: u32, expected: Option<Kind>) -> Result<Value, String> {
        let list = self.next() == Some('[');
        let close = if list { ']' } else { '}' };
        self.inner_space();
        if list {
            let start = (self.chars.clone(), self.line, self.column);
            if self.scan_generator() {
                return self.comprehension(depth, expected, start);
            }
        }
        let mut key = expected.as_ref().and_then(Kind::item);
        let mut value = if let Some(Dict(_, v)) = expected {
            Some(v)
        } else {
            None
        };
        let mut pairs = value.is_some();
        let mut parts = vec![];
        let mut spreads = vec![];
        if !self.eat(close) {
            loop {
                if list && self.token("...") {
                    let seq = self.expr(0, depth + 1)?;
                    let Some(List(t)) = seq.ty.group() else {
                        return Err(self.error("Expected list after ..."));
                    };
                    if key.is_some_and(|k| k != t) {
                        return Err(self.error("Spread type mismatch"));
                    }
                    key = Some(t);
                    spreads.push(parts.len());
                    parts.push(seq.emit());
                    if !self.separator(close)? {
                        break;
                    }
                    continue;
                }
                let x = self.typed_expr(key, depth + 1)?;
                key = Some(x.ty);
                if !list && self.eat(':') {
                    if !pairs && !parts.is_empty() {
                        return Err(self.error("Ожидается элемент множества"));
                    }
                    pairs = true;
                    let y = self.typed_expr(value, depth + 1)?;
                    value = Some(y.ty);
                    parts.push(format!("{{{},{}}}", x.emit(), y.emit()));
                } else {
                    if pairs {
                        return Err(self.error("Ожидается пара ключ: значение"));
                    }
                    parts.push(x.emit())
                }
                if !self.separator(close)? {
                    break;
                }
            }
        }
        let t = key.ok_or_else(|| self.error("Укажите тип пустой коллекции"))?;
        let k = if list {
            if let Some(Array(_, n)) = expected {
                if parts.len() != n {
                    return Err(self.error(&format!(
                        "В массиве ожидается {n} элементов, получено {}",
                        parts.len()
                    )));
                }
                Array(t, n)
            } else {
                List(t)
            }
        } else if let Some(v) = value {
            Dict(t, v)
        } else {
            Set(t)
        };
        let array = matches!(k, Array(..));
        let ty = self.compound(k)?;
        if !spreads.is_empty() {
            if array {
                return Err(self.error("Spread requires a list"));
            }
            let mut code = format!("([&](){{{} out;", ty.native());
            for (i, p) in parts.iter().enumerate() {
                if spreads.contains(&i) {
                    write!(code,"{{auto xs={p};out.data().insert(out.data().end(),xs.data().begin(),xs.data().end());}}").unwrap()
                } else {
                    write!(code, "out.append({p});").unwrap()
                }
            }
            return Ok(Value::runtime(ty, code + "return out;}())"));
        }
        let mut items = parts.join(",");
        if array {
            items = format!("{{}},{{{items}}}")
        }
        Ok(Value::runtime(ty, format!("{}{{{items}}}", ty.native())))
    }

    pub(super) fn member_test(&mut self, left: Value, depth: u32) -> Result<String, String> {
        let (code, t) = match self.source(depth)? {
            Source::Range(code, _) => (code, I(64)),
            Source::Items(v) if v.ty == Str => {
                if !matches!(left.ty, Char | Str) {
                    return Err(self.error("Для поиска в строке ожидается str или char"));
                }
                return Ok(format!("{}.find({})!=str::npos", v.emit(), left.emit()));
            }
            Source::Items(v) => {
                let k = v.ty.group().unwrap();
                if let Tuple(ts) = k {
                    let mut tests = vec![];
                    for (i, t) in ts.iter().enumerate() {
                        if let Ok(x) = left.cast(*t) {
                            tests.push(format!("tupleValue.get<{i}>()=={}", x.emit()))
                        }
                    }
                    if tests.is_empty() {
                        return Err(self.error("Тип отсутствует в кортеже"));
                    }
                    return Ok(format!(
                        "([&](){{auto tupleValue={};return {};}}())",
                        v.emit(),
                        tests.join("||")
                    ));
                }
                (v.emit(), k.item().unwrap())
            }
        };
        let x = self.convert(left, Some(t))?;
        Ok(format!("{code}.contains({})", x.emit()))
    }
    pub(super) fn iterable(&mut self, depth: u32) -> Result<Source, String> {
        let src = self.source(depth)?;
        if let Source::Items(ref v) = src {
            if v.ty.group().and_then(|k| k.item()).is_none() {
                return Err(self.error("Для цикла нужна коллекция с единым типом элементов"));
            }
        }
        Ok(src)
    }
    // Find a top-level 'for' before parsing the element expression, because
    // the loop variable is declared to its right. Ignore strings and nesting.
    fn scan_generator(&mut self) -> bool {
        let saved = (self.chars.clone(), self.line, self.column);
        let mut nested = 0;
        let mut quote = None;
        let mut ident = false;
        let mut raw = false;
        while let Some(c) = self.chars.peek().copied() {
            if let Some(q) = quote {
                self.next();
                if c == q {
                    quote = None
                } else if c == '\\' && !raw {
                    self.next();
                }
                continue;
            }
            if nested == 0 && !ident && c == 'f' && self.token("for") {
                return true;
            }
            if nested == 0 && matches!(c, ']' | ',') {
                break;
            }
            if self.token("//") {
                while self.peek() != '\n' {
                    self.next();
                }
                continue;
            }
            raw = c == 'r' && self.chars.clone().nth(1) == Some('"');
            if raw {
                self.next();
            }
            let c = self.next().unwrap();
            match c {
                '"' | '\'' => quote = Some(c),
                '[' | '{' | '(' => nested += 1,
                ']' | '}' | ')' => nested -= 1,
                _ => {}
            }
            ident = ident_char(c);
        }
        (self.chars, self.line, self.column) = saved;
        false
    }
    fn comprehension(
        &mut self,
        depth: u32,
        expected: Option<Kind>,
        start: (Peekable<Chars<'a>>, usize, usize),
    ) -> Result<Value, String> {
        let name = self.name()?;
        self.space();
        if reserved(&name) || !self.token("in") {
            return Err(self.error("Ожидается for имя in коллекция"));
        }
        let src = self.iterable(depth + 1)?;
        let slot = format!("item{depth}");
        let ty = src.item();
        let prev = self.env.insert(
            name.clone(),
            Binding {
                ty,
                depth: depth + 1,
                slot: slot.clone(),
                mutable: false,
                value: Some(Value::runtime(ty, slot.clone())),
            },
        );
        self.space();
        let mut filter = String::new();
        if self.token("if") {
            let cond = self.expr(0, depth + 1)?;
            filter = format!("if(!({}))continue;", self.boolean(&cond)?);
        }
        self.inner_space();
        self.expect(']')?;
        let end = (self.chars.clone(), self.line, self.column);
        (self.chars, self.line, self.column) = start;
        let hint = if let Some(List(t)) = expected {
            Some(t)
        } else {
            None
        };
        let element = self.typed_expr(hint, depth + 1)?;
        self.inner_space();
        if !self.token("for") {
            return Err(self.error("Ожидается for"));
        }
        (self.chars, self.line, self.column) = end;
        self.env.remove(&name);
        if let Some(b) = prev {
            self.env.insert(name, b);
        }
        let list = self.compound(List(element.ty))?;
        let id = format!("src{depth}");
        let out = format!("result{depth}");
        // A range has fixed cardinality. For numeric output and plain structs we can fill
        // consecutive slots directly, without an append per element.
        let direct = filter.is_empty()
            && matches!(src, Source::Range(..))
            && (matches!(element.ty, I(_) | U(_) | F(_))
                || crate::math::name(element.ty).is_some()
                || matches!(element.ty, Named(_))
                    && self
                        .records
                        .get(&element.ty.label())
                        .is_some_and(|r| r.plain()));
        let reserve = if !filter.is_empty() {
            String::new()
        } else if direct {
            format!("auto count{depth}=cel_count({id});if(u64(count{depth})>268435456/sizeof({}))count{depth}=0;{out}.data().resize(count{depth});i64 pos{depth}=0;",element.ty.native())
        } else if matches!(src, Source::Range(..)) {
            format!("{out}.grow_for({id});")
        } else {
            format!("{out}.reserve({id}.size());")
        };
        let init = src.start(&id, &slot, &reserve);
        let store = if direct {
            format!("if(count{depth}){out}.data()[pos{depth}++]=elem{depth};else {out}.append(elem{depth});")
        } else {
            format!("{out}.append(std::move(elem{depth}));")
        };
        Ok(Value::runtime(
            list,
            format!(
                "([&](){{{} {out};{init}{filter}auto elem{depth}={};{store}}}return {out};}}())",
                list.native(),
                element.emit()
            ),
        ))
    }

    pub(super) fn indexed(&mut self, v: Value, depth: u32) -> Result<Value, String> {
        let Some(k) = v.ty.group() else {
            return self.subscript(v, depth);
        };
        if let Dict(key, t) = k {
            let i = self.typed_expr(Some(key), depth + 1)?;
            self.expect(']')?;
            return Ok(Value::runtime(t, format!("{}.at({})", v.emit(), i.emit())));
        }
        if matches!(k, Set(_)) {
            return Err(self.error("У множества нет индексов"));
        }
        let mut args = vec![];
        loop {
            self.space();
            let arg = if matches!(self.peek(), ':' | ']') {
                None
            } else {
                Some(self.typed_expr(Some(I(64)), depth + 1)?)
            };
            args.push(arg);
            if !self.eat(':') {
                break;
            }
            if args.len() == 3 {
                return Err(self.error("Лишняя граница среза"));
            }
        }
        self.expect(']')?;
        if args.len() == 1 {
            let i = args
                .pop()
                .flatten()
                .ok_or_else(|| self.error("Ожидается индекс"))?;
            if let Tuple(ref ts) = k {
                if let Some(n) = i.known_i64() {
                    let j = if n < 0 { ts.len() as i64 + n } else { n } as usize;
                    let t = ts
                        .get(j)
                        .ok_or_else(|| self.error("Индекс кортежа вне границ"))?;
                    return Ok(Value::runtime(*t, format!("{}.get<{j}>()", v.emit())));
                }
            }
            let t = k
                .item()
                .ok_or_else(|| self.error("Для разнородного кортежа нужен постоянный индекс"))?;
            return Ok(Value::runtime(t, format!("{}.at({})", v.emit(), i.emit())));
        }
        if matches!(k, Tuple(_)) {
            return Err(self.error("Срез требует список или массив"));
        }
        let ty = self.compound(List(k.item().unwrap()))?;
        let mut setup = String::new();
        let mut bounds = vec![];
        for (j, arg) in args.iter().enumerate() {
            if let Some(i) = arg {
                write!(setup, "Index bound{j}{{true,{}}};", i.emit()).unwrap();
                bounds.push(format!("bound{j}"));
            } else {
                bounds.push("Index{}".into())
            }
        }
        Ok(Value::runtime(
            ty,
            format!(
                "([&](){{auto&& seq={};{setup}return seq.slice({});}}())",
                v.emit(),
                bounds.join(",")
            ),
        ))
    }

    pub(super) fn mutate(&mut self, name: &str) -> Result<(), String> {
        let b = self
            .env
            .get(name)
            .ok_or_else(|| self.error("Неизвестная коллекция"))?
            .clone();
        let k =
            b.ty.group()
                .ok_or_else(|| self.error("Ожидается коллекция"))?;
        if b.value.is_none() {
            return Err(self.error("Коллекция не инициализирована"));
        }
        if !b.mutable && matches!(k, Array(..)) {
            return Err(self.error("Для изменения массива требуется var"));
        }
        let begin = self.cpp.len();
        let target = b.slot;
        self.dynamic = true;
        self.cpp.push('{');
        if b.depth == 0 && self.current.is_some() {
            write!(self.cpp, "load_global(ready{target},{target});").unwrap()
        }
        if self.eat('.') {
            let method = self.name()?;
            if let List(t) = k {
                if matches!(
                    method.as_str(),
                    "insert" | "shuffle" | "reverse" | "sort" | "sort_by"
                ) {
                    self.expect('(')?;
                    let seq = format!("{target}.data()");
                    let op = match method.as_str() {
                        "insert" => {
                            let i = self.typed_expr(Some(I(64)), 0)?;
                            self.expect(',')?;
                            let x = self.typed_expr(Some(t), 0)?;
                            format!("cel_ex_insert({target},{},{})", i.emit(), x.emit())
                        }
                        "shuffle" => format!("cel_ex_shuffle({target})"),
                        "sort_by" => {
                            let f = self.callback(t, 0)?;
                            if !matches!(f.ty, I(_) | U(_) | F(_) | Char | Str) {
                                return Err(self.error("Expected ordered key"));
                            }
                            format!("auto key={};std::stable_sort({seq}.begin(),{seq}.end(),[&](const auto& a,const auto& b){{return key(a)<key(b);}})",f.emit())
                        }
                        "sort" if !matches!(t, I(_) | U(_) | F(_) | Char | Str | Bool) => {
                            return Err(self.error("Use sort_by for records"))
                        }
                        _ => format!("std::{method}({seq}.begin(),{seq}.end())"),
                    };
                    self.expect(')')?;
                    writeln!(self.cpp, "{op};}}").unwrap();
                    return Ok(());
                }
            }
            let arg = match (&k, method.as_str()) {
                (List(t), "append" | "remove")
                | (Set(t), "add" | "remove")
                | (Dict(t, _), "remove") => Some(*t),
                (List(_), "reserve") => Some(I(64)),
                (List(_) | Set(_) | Dict(..), "clear") => None,
                _ => return Err(self.error(&format!("У {} нет метода {method}", b.ty.label()))),
            };
            self.expect('(')?;
            let code = if let Some(t) = arg {
                self.typed_expr(Some(t), 0)?.emit()
            } else {
                String::new()
            };
            self.expect(')')?;
            writeln!(self.cpp, "{target}.{method}({code});}}").unwrap();
            if matches!(method.as_str(), "append" | "add")
                && (b.depth != 0 || self.current.is_none())
            {
                self.last_growth = Some(Growth {
                    begin,
                    end: self.cpp.len(),
                    target,
                    key: (method == "add").then_some(code),
                });
            }
        } else {
            self.expect('[')?;
            let (idx, t) = match k {
                List(t) | Array(t, _) => (I(64), t),
                Dict(key, t) => (key, t),
                _ => return Err(self.error("Индексированное присваивание недопустимо")),
            };
            let key = self.typed_expr(Some(idx), 0)?;
            self.expect(']')?;
            self.space();
            let op = ["**=", "div=", "+=", "-=", "*=", "/=", "%=", "++", "--", "="]
                .into_iter()
                .find(|op| self.token(op))
                .ok_or_else(|| self.error("Ожидается присваивание"))?;
            write!(self.cpp, "auto key={};", key.emit()).unwrap();
            let value = if op == "=" {
                self.typed_expr(Some(t), 0)?
            } else {
                write!(self.cpp, "auto previous={target}.at(key);").unwrap();
                let rhs = if matches!(op, "++" | "--") {
                    Value::number("1")?
                } else {
                    self.expr(0, 0)?
                };
                Value::runtime(t, "previous".into())
                    .binary(&op[..op.len() - 1], &rhs)
                    .and_then(|v| v.cast(t))
                    .map_err(|e| self.error(&e))?
            };
            writeln!(self.cpp, "{target}.put(key,{});}}", value.emit()).unwrap();
            if matches!(k, Dict(..)) && op == "=" && (b.depth != 0 || self.current.is_none()) {
                self.last_growth = Some(Growth {
                    begin,
                    end: self.cpp.len(),
                    target,
                    key: Some(key.emit()),
                });
            }
        }
        Ok(())
    }

    pub(super) fn unpack(
        &mut self,
        first: String,
        depth: u32,
        line: usize,
        op: &str,
    ) -> Result<(), String> {
        let assign = op == "=";
        let mutable = op != "let";
        let mut names = vec![first];
        let mut rest = None;
        while self.eat(',') {
            self.space();
            if self.eat('*') && rest.replace(names.len()).is_some() {
                return Err(self.error("Only one rest binding is allowed"));
            }
            names.push(if assign {
                self.reference()?
            } else if depth == 0 {
                self.declared()?
            } else {
                self.name()?
            });
            self.space()
        }
        if op == ":=" {
            self.expect(':')?;
        }
        self.expect('=')?;
        if assign {
            for name in &names {
                if let Some(b) = self.env.get(name) {
                    self.narrow.remove(&b.slot);
                }
            }
        }
        let n = names.len();
        let value = self.expr(0, 0)?;
        self.dynamic = true;
        let values = if let Some(index) = rest {
            let Some(List(t)) = value.ty.group() else {
                return Err(self.error("Rest binding requires list"));
            };
            let tail = n - index - 1;
            writeln!(
                self.cpp,
                "auto unpack{line}={};if(unpack{line}.size()<{})fail(\"Too few items\");",
                value.emit(),
                n - 1
            )
            .unwrap();
            (0..n).map(|i|if i==index{Value::runtime(value.ty,format!("unpack{line}.slice(Index{{true,{index}}},Index{{true,unpack{line}.size()-{tail}}})"))}
                else{let j=if i<index{i as i64}else{i as i64-n as i64};Value::runtime(t,format!("unpack{line}.at({j})"))}).collect()
        } else if self.peek() == ',' {
            // Snapshot every RHS in source order before touching any target.
            // Scalar swaps need neither a tuple object nor the collection runtime.
            let mut items = vec![value];
            while self.eat(',') {
                items.push(self.expr(0, 0)?)
            }
            if items.len() != n {
                return Err(self.error("Неверное число значений при распаковке"));
            }
            for (i, item) in items.iter_mut().enumerate() {
                if item.code.is_some() {
                    let temp = format!("part{line}_{i}");
                    writeln!(self.cpp, "auto {temp}={};", item.emit()).unwrap();
                    *item = Value::runtime(item.ty, temp);
                }
            }
            items
        } else {
            let (types, tuple) = match value.ty.group() {
                Some(Tuple(ts)) if ts.len() == n => (ts, true),
                Some(Array(t, len)) if len == n => (vec![t; n], false),
                Some(List(t)) => (vec![t; n], false),
                _ => {
                    return Err(self
                        .error("Для распаковки нужен кортеж, список или массив подходящей длины"))
                }
            };
            writeln!(self.cpp, "auto unpack{line}={};", value.emit()).unwrap();
            if matches!(value.ty.group(), Some(List(_))) {
                writeln!(
                    self.cpp,
                    r#"if(unpack{line}.size()!={n})fail("ValueError: длина при распаковке");"#
                )
                .unwrap();
            }
            types
                .into_iter()
                .enumerate()
                .map(|(i, ty)| {
                    let get = if tuple {
                        format!("get<{i}>()")
                    } else {
                        format!("at({i})")
                    };
                    Value::runtime(ty, format!("unpack{line}.{get}"))
                })
                .collect()
        };
        let mut seen = HashSet::new();
        for (i, (name, value)) in names.into_iter().zip(values).enumerate() {
            if name == "_" {
                continue;
            }
            let ty = value.ty;
            let slot = format!("v{line}_{i}");
            let read = value.emit();
            if assign {
                if !seen.insert(name.clone()) {
                    return Err(self.error("Повторное имя при распаковке"));
                }
                let b = self
                    .env
                    .get(&name)
                    .ok_or_else(|| self.error(&format!("Неизвестное имя {name}")))?;
                if !b.mutable {
                    return Err(self.error(&format!("Нельзя изменить {name}")));
                }
                let rhs = value.cast(b.ty).map_err(|e| self.error(&e))?;
                writeln!(self.cpp, "{}={};", b.slot, rhs.emit()).unwrap();
                if b.depth == 0 && !self.functions.is_empty() {
                    writeln!(self.cpp, "ready{}=true;", b.slot).unwrap()
                }
                self.env.get_mut(&name).unwrap().value = Some(rhs);
                continue;
            }
            if reserved(&name)
                || name == "self"
                || self.records.contains_key(&name)
                || self.env.get(&name).is_some_and(|b| b.depth == depth)
                || self.overloads.contains_key(&name)
            {
                return Err(self.error("Недопустимое имя при распаковке"));
            }
            if self.env.contains_key(&name) {
                self.warning(&name)
            }
            if depth == 0 && !self.functions.is_empty() {
                writeln!(
                    self.globals,
                    "static {} {slot};static bool ready{slot};",
                    ty.native()
                )
                .unwrap();
                writeln!(self.cpp, "{slot}={read};ready{slot}=true;").unwrap();
            } else if let Some(post) = self
                .loops
                .last_mut()
                .and_then(Option::as_mut)
                .filter(|p| p.depth == depth)
            {
                writeln!(post.declarations, "{} {slot};", ty.native()).unwrap();
                writeln!(self.cpp, "{slot}={read};").unwrap();
            } else {
                writeln!(self.cpp, "auto {slot}={read};").unwrap()
            }
            (self.report)(line, &name, ty);
            self.env.insert(
                name,
                Binding {
                    ty,
                    depth,
                    mutable,
                    slot: slot.clone(),
                    value: Some(Value::runtime(ty, slot)),
                },
            );
        }
        Ok(())
    }
}
