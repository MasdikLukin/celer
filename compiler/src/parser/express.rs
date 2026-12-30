use super::*;
use crate::value::Kind::*;
use Type::*;

#[derive(Clone)]
pub(super) struct Lambda<'a> {
    chars: Peekable<Chars<'a>>,
    line: usize,
    column: usize,
    captures: HashMap<String, Binding>,
}
impl<'a> Parser<'a> {
    pub(super) fn continuation(&mut self) {
        if self.peek() != '\n' {
            return;
        }
        let mut scan = self
            .chars
            .clone()
            .skip(1)
            .skip_while(|x| matches!(x, ' ' | '\t'));
        if matches!(
            (scan.next(), scan.next()),
            (Some('.'), _) | (Some('|'), Some('>'))
        ) {
            self.next();
            self.space();
        }
    }
    pub(super) fn pipeline(&mut self, mut v: Value) -> Result<Value, String> {
        while self.token("|>") {
            let name = self.reference()?;
            v = if v.ty == Str && matches!(name.as_str(), "trim" | "upper" | "lower" | "capitalize")
            {
                self.string_method(v, &name, 0, false)?
            } else if self.lambda_id(&name).is_some() {
                self.apply_lambda(&name, v, 0)?
            } else {
                let (out, code) = self.resolve(&name, &[(None, v)], self.column)?;
                let Output::Typed(t) = out else {
                    return Err(self.error("Pipeline requires a value"));
                };
                Value::runtime(t, code)
            };
            self.space();
            self.continuation()
        }
        Ok(v)
    }
    pub(super) fn string_method(
        &mut self,
        v: Value,
        name: &str,
        d: u32,
        call: bool,
    ) -> Result<Value, String> {
        let (ty, params) = match name {
            "upper" | "lower" | "capitalize" | "trim" => (Str, vec![]),
            "contains" | "starts_with" | "ends_with" => (Bool, vec![Str]),
            "split" => (List(Str).intern()?, vec![Str]),
            "replace" => (Str, vec![Str, Str]),
            "repeat" => (Str, vec![I(64)]),
            "len" => (I(64), vec![]),
            _ => return Err(self.error("Unknown string method")),
        };
        if call {
            self.expect('(')?
        }
        let mut args = vec![v.emit()];
        for (i, t) in params.into_iter().enumerate() {
            if i != 0 {
                self.expect(',')?
            }
            args.push(self.typed_expr(Some(t), d + 1)?.emit())
        }
        if call {
            self.expect(')')?
        }
        let f = match name {
            "upper" | "lower" | "capitalize" => {
                args.push(
                    match name {
                        "lower" => "0",
                        "upper" => "1",
                        _ => "2",
                    }
                    .into(),
                );
                "cel_ex_case".into()
            }
            "len" => "str_len".into(),
            _ => format!("cel_ex_{name}"),
        };
        Ok(Value::runtime(ty, format!("{f}({})", args.join(","))))
    }
    // Keep the lexical environment, specialize the expression at its argument type.
    pub(super) fn declare_lambda(&mut self, name: &str, depth: u32) -> Result<bool, String> {
        let saved = (self.chars.clone(), self.column);
        let ok = self.name().is_ok() && {
            self.space();
            self.token("=>")
        };
        (self.chars, self.column) = saved;
        if !ok {
            return Ok(false);
        }
        let slot = format!("lambda{}", self.line);
        self.lambdas.insert(
            slot.clone(),
            Lambda {
                chars: self.chars.clone(),
                line: self.line,
                column: self.column,
                captures: self.env.clone(),
            },
        );
        self.env.insert(
            name.into(),
            Binding {
                slot,
                depth,
                ty: Any,
                value: None,
                mutable: false,
            },
        );
        while self.peek() != '\n' {
            self.next();
        }
        Ok(true)
    }
    pub(super) fn lambda_id(&self, name: &str) -> Option<&Lambda<'a>> {
        self.lambdas.get(&self.env.get(name)?.slot)
    }
    pub(super) fn apply_lambda(&mut self, name: &str, arg: Value, d: u32) -> Result<Value, String> {
        let l = self.lambda_id(name).unwrap().clone();
        let saved = (
            self.chars.clone(),
            self.line,
            self.column,
            std::mem::replace(&mut self.env, l.captures),
        );
        (self.chars, self.line, self.column) = (l.chars, l.line, l.column);
        let body = self.callback(arg.ty, d)?;
        if self.peek() != '\n' && !self.token("//") {
            return Err(self.error("Unexpected lambda suffix"));
        }
        (self.chars, self.line, self.column, self.env) = saved;
        Ok(Value::runtime(
            body.ty,
            format!("({})({})", body.emit(), arg.emit()),
        ))
    }
    pub(super) fn callback(&mut self, t: Type, d: u32) -> Result<Value, String> {
        let n = self.name()?;
        self.space();
        let slot = format!("arg{}_{}", self.line, self.column);
        let arg = Value::runtime(t, slot.clone());
        let v = if self.token("=>") {
            let prior = self.env.insert(
                n.clone(),
                Binding {
                    slot: slot.clone(),
                    ty: t,
                    depth: 1000,
                    mutable: false,
                    value: Some(arg),
                },
            );
            let v = self.expr(0, d + 1)?;
            self.env.remove(&n);
            if let Some(old) = prior {
                self.env.insert(n, old);
            }
            v
        } else if self.lambda_id(&n).is_some() {
            self.apply_lambda(&n, arg, d + 1)?
        } else {
            return Err(self.error("Expected x => expression"));
        };
        Ok(Value::runtime(
            v.ty,
            format!("[&](const {}& {slot}){{return {};}}", t.native(), v.emit()),
        ))
    }
    pub(super) fn list_method(
        &mut self,
        v: Value,
        mut t: Type,
        first: &str,
        d: u32,
    ) -> Result<Value, String> {
        self.expect('(')?;
        let src = v.emit();
        let mut method = first.to_owned();
        let mut body = String::new();
        let mut n = 0;
        while matches!(method.as_str(), "map" | "filter") {
            let f = self.callback(t, d)?;
            self.expect(')')?;
            if method == "map" {
                write!(body, "auto item{}=({})(item{n});", n + 1, f.emit()).unwrap();
                n += 1;
                t = f.ty;
            } else {
                if f.ty != Bool {
                    return Err(self.error("filter requires bool"));
                }
                write!(body, "if(!({})(item{n}))continue;", f.emit()).unwrap();
            }
            self.space();
            self.continuation();
            let saved = (self.chars.clone(), self.column);
            if self.eat('.') {
                method = self.name()?;
                if matches!(
                    method.as_str(),
                    "map"
                        | "filter"
                        | "sum"
                        | "min"
                        | "max"
                        | "average"
                        | "any"
                        | "all"
                        | "find"
                        | "count"
                ) {
                    self.expect('(')?;
                    continue;
                }
            }
            (self.chars, self.column) = saved;
            method = "collect".into();
            break;
        }
        let item = format!("item{n}");
        let (ty, init, step, finish) = match method.as_str() {
            "collect" => {
                let out = List(t).intern()?;
                (
                    out,
                    format!("{} out;", out.native()),
                    format!("out.append(std::move({item}));"),
                    "out".into(),
                )
            }
            "sum" | "average" if matches!(t, I(_) | U(_) | F(_)) => {
                let avg = method == "average";
                let out = if avg { F(64) } else { t };
                (
                    out,
                    format!("{} total=0; i64 count=0;", out.native()),
                    if avg {
                        format!("total+={item};++count;")
                    } else {
                        format!("total=calc('+',total,{item});")
                    },
                    if avg {
                        "count?total/count:0.".into()
                    } else {
                        "total".into()
                    },
                )
            }
            "min" | "max" | "first" | "last" | "find" => {
                let out = Maybe(t).intern()?;
                let cond = match method.as_str() {
                    "find" => {
                        let f = self.callback(t, d)?;
                        if f.ty != Bool {
                            return Err(self.error("find requires bool"));
                        }
                        format!("({})({item})", f.emit())
                    }
                    "min" | "max" if matches!(t, I(_) | U(_) | F(_) | Char | Str) => format!(
                        "!out.has()||{item}{}out.get()",
                        if method == "min" { "<" } else { ">" }
                    ),
                    "first" | "last" => "true".into(),
                    _ => return Err(self.error("Expected ordered values")),
                };
                let stop = if matches!(method.as_str(), "find" | "first") {
                    "break;"
                } else {
                    ""
                };
                (
                    out,
                    format!("{} out;", out.native()),
                    format!("if({cond}){{out={item};{stop}}}"),
                    "out".into(),
                )
            }
            "all" | "any" => {
                let f = self.callback(t, d)?;
                if f.ty != Bool {
                    return Err(self.error("Predicate must return bool"));
                }
                let yes = method == "any";
                (
                    Bool,
                    String::new(),
                    format!("if(({})({item})=={yes})return {yes};", f.emit()),
                    (!yes).to_string(),
                )
            }
            "count" => {
                self.space();
                let cond = if self.peek() == ')' {
                    "true".into()
                } else {
                    let f = self.callback(t, d)?;
                    if f.ty != Bool {
                        return Err(self.error("count requires bool"));
                    }
                    format!("({})({item})", f.emit())
                };
                (
                    I(64),
                    "i64 count=0;".into(),
                    format!("if({cond})++count;"),
                    "count".into(),
                )
            }
            "chunk" | "zip" | "unique" | "flatten" => {
                let mut args = src;
                let out = match method.as_str() {
                    "unique" => v.ty,
                    "flatten" if matches!(t.group(), Some(List(_))) => t,
                    "chunk" => {
                        args += &format!(",{}", self.typed_expr(Some(I(64)), d + 1)?.emit());
                        List(v.ty).intern()?
                    }
                    "zip" => {
                        let b = self.expr(0, d + 1)?;
                        let Some(List(u)) = b.ty.group() else {
                            return Err(self.error("Expected list"));
                        };
                        args += &format!(",{}", b.emit());
                        List(Tuple(vec![t, u]).intern()?).intern()?
                    }
                    _ => return Err(self.error("Expected nested lists")),
                };
                self.expect(')')?;
                return Ok(Value::runtime(out, format!("cel_ex_{method}({args})")));
            }
            _ => return Err(self.error(&format!("Unknown list method {method}"))),
        };
        if method != "collect" {
            self.expect(')')?
        }
        Ok(Value::runtime(ty,format!("([&](){{auto seq={src};{init}for(i64 k=0;k<seq.size();++k){{auto item0=seq.at(k);{body}{step}}}return {finish};}}())")))
    }
}
