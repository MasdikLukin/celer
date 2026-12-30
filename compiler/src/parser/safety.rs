use super::*;
use crate::value::Kind::*;

impl Parser<'_> {
    pub(super) fn constructor(
        &mut self,
        n: &str,
        want: Option<Type>,
        d: u32,
    ) -> Result<Value, String> {
        if matches!(n, "null" | "None") {
            return Ok(Value::runtime(Null.intern()?, "cel_null{}".into()));
        }
        self.expect('(')?;
        let (target, method) = match (n, want.and_then(Type::kind)) {
            ("Some", _) => (want.and_then(Type::optional), ""),
            ("Ok", Some(ResultOf(t, _))) => (Some(t), "ok"),
            ("Err", Some(ResultOf(_, e))) => (Some(e), "err"),
            _ => return Err(self.error("Specify Result[T, E] for Ok or Err")),
        };
        let v = self.typed_expr(target, d + 1)?;
        self.expect(')')?;
        if n == "Some" {
            return v.cast(Maybe(v.ty).intern()?);
        }
        let t = want.unwrap();
        Ok(Value::runtime(
            t,
            format!("{}::{method}({})", t.native(), v.emit()),
        ))
    }
    pub(super) fn fallback(&mut self, v: Value, d: u32) -> Result<Value, String> {
        let t =
            v.ty.optional()
                .ok_or_else(|| self.error("Use ?? with an optional value"))?;
        self.lazy += 1;
        let b = self.typed_expr(Some(t), d + 1)?;
        self.lazy -= 1;
        Ok(Value::runtime(
            t,
            format!(
                "([&]() -> {} {{auto&& opt={};if(opt.has())return opt.get();return {};}}())",
                t.native(),
                v.emit(),
                b.emit()
            ),
        ))
    }
    pub(super) fn safe_access(&mut self, v: Value, d: u32, index: bool) -> Result<Value, String> {
        let t = v.ty.optional().unwrap_or(v.ty);
        let id = format!("base{d}");
        let mut guard = String::new();
        let base = if v.ty.optional().is_some() {
            guard = format!("if(!{id}.has())return {{}};");
            format!("{id}.get()")
        } else {
            id.clone()
        };
        self.lazy += 1;
        let item = if index {
            let (key, out) = match t.group() {
                Some(Dict(k, t)) => (k, t),
                Some(List(t) | Array(t, _)) => (Type::I(64), t),
                _ if t == Type::Str => (Type::I(64), Type::Char),
                _ => return Err(self.error("Expected list, array, dict or str before ?[")),
            };
            let i = self.typed_expr(Some(key), d + 1)?;
            self.expect(']')?;
            write!(guard, "auto key={};", i.emit()).unwrap();
            if matches!(t.group(), Some(Dict(..))) {
                write!(guard, "if(!{base}.contains(key))return {{}};").unwrap()
            } else {
                let size = if t == Type::Str {
                    format!("str_len({base})")
                } else {
                    format!("{base}.size()")
                };
                write!(guard, "i64 n={size};if(key < -n || key>=n)return {{}};").unwrap()
            }
            Value::runtime(
                out,
                if t == Type::Str {
                    format!("Slice{{{base},Index{{true,key}}}}.take(true)")
                } else {
                    format!("{base}.at(key)")
                },
            )
        } else {
            if v.ty.optional().is_none() {
                return Err(self.error("Expected optional value before ?."));
            }
            self.read_member(Value::runtime(t, base), d + 1)?
        };
        self.lazy -= 1;
        let out = if item.ty.optional().is_some() {
            item.ty
        } else {
            Maybe(item.ty).intern()?
        };
        Ok(Value::runtime(
            out,
            format!(
                "([&]()->{}{{auto&& {id}={};{guard}return {};}}())",
                out.native(),
                v.emit(),
                item.emit()
            ),
        ))
    }
    pub(super) fn propagate(&self, v: Value) -> Result<Value, String> {
        if self.cleanup {
            return Err(self.error("Cannot propagate from cleanup"));
        }
        let out = self.current.map(|id| self.functions[id].result);
        let Some(Output::Typed(t)) = out else {
            return Err(self.error("Postfix ? requires a function returning Option or Result"));
        };
        match (v.ty.kind(), t.kind()) {
            (Some(Maybe(x)), Some(Maybe(_))) => {
                Ok(Value::runtime(x, format!("cel_take({})", v.emit())))
            }
            (Some(ResultOf(x, e)), Some(ResultOf(_, f))) if e == f => {
                Ok(Value::runtime(x, format!("cel_take({})", v.emit())))
            }
            (_, Some(ResultOf(_, Type::Str))) if v.emit().starts_with("IO::") => Ok(
                Value::runtime(v.ty, format!("cel_attempt([&](){{return {};}})", v.emit())),
            ),
            _ => Err(self.error("Incompatible error or optional type for postfix ?")),
        }
    }
    // Recognize a complete null test only. Never narrow through an OR.
    pub(super) fn null_test(&mut self) -> Option<(String, bool)> {
        let saved = (self.chars.clone(), self.column);
        let fact = (|| {
            let left = self.reference().ok()?;
            self.space();
            let yes = if self.token("!=") {
                true
            } else if self.token("==") {
                false
            } else {
                return None;
            };
            let right = self.reference().ok()?;
            self.space();
            if self.peek() != ':' {
                if !(if yes {
                    self.token("and")
                } else {
                    self.token("or")
                }) {
                    return None;
                }
                let rest = self
                    .chars
                    .clone()
                    .take_while(|&c| c != '\n')
                    .collect::<String>();
                if yes && rest.split_whitespace().any(|w| w == "or") {
                    return None;
                }
            }
            let name = match (left.as_str(), right.as_str()) {
                ("null" | "None", n) | (n, "null" | "None") => n,
                _ => return None,
            };
            let b = self.env.get(name)?;
            b.ty.optional()?;
            Some((b.slot.clone(), yes))
        })();
        (self.chars, self.column) = saved;
        fact
    }
}

fn error_type(name: &str) -> bool {
    matches!(
        name,
        "Error"
            | "ValueError"
            | "IOError"
            | "FileNotFoundError"
            | "KeyError"
            | "IndexError"
            | "OverflowError"
            | "ZeroDivisionError"
            | "RuntimeError"
    )
}
impl Parser<'_> {
    pub(super) fn raise_error(&mut self) -> Result<(), String> {
        let kind = self.name()?;
        if !error_type(&kind) {
            return Err(self.error("Unknown error type"));
        }
        self.expect('(')?;
        let message = self.typed_expr(Some(Type::Str), 0)?;
        self.expect(')')?;
        writeln!(
            self.cpp,
            "throw cel_failure(\"{kind}\",{});",
            message.emit()
        )
        .unwrap();
        self.exits = true;
        self.dynamic = true;
        Ok(())
    }
    pub(super) fn with_file(&mut self, indent: usize, depth: u32) -> Result<(), String> {
        self.dynamic = true;
        let file = self.expr(0, 0)?;
        if !file.ty.label().ends_with(":File") || !self.token("as") {
            return Err(self.error("Expected with fs.open(...) as file"));
        }
        let name = self.name()?;
        let slot = format!("file{}", self.line);
        let outer = self.env.clone();
        self.env.insert(
            name,
            Binding {
                depth: depth + 1,
                mutable: false,
                ty: file.ty,
                value: Some(Value::runtime(file.ty, slot.clone())),
                slot: slot.clone(),
            },
        );
        writeln!(
            self.cpp,
            "{{auto {slot}={};auto guard{slot}=cel_guard([&](){{IO::fs_File_close({slot});}});",
            file.emit()
        )
        .unwrap();
        self.suite(indent, depth)?;
        self.env = outer;
        self.cpp.push('}');
        Ok(())
    }
    pub(super) fn deferred(&mut self, depth: u32) -> Result<(), String> {
        let line = self.line;
        let n = self.reference()?;
        self.space();
        if reserved(&n) && n != "print" || !matches!(self.peek(), '(' | '.') {
            return Err(self.error("Expected a call after defer"));
        }
        self.dynamic = true;
        self.narrow.clear();
        writeln!(self.cpp, "auto deferred{line}=cel_guard([&](){{").unwrap();
        let saved = self.cleanup;
        self.cleanup = true;
        self.statement(n, depth)?;
        self.cleanup = saved;
        self.cpp.push_str("});");
        Ok(())
    }
    pub(super) fn try_block(&mut self, indent: usize, depth: u32) -> Result<(), String> {
        self.dynamic = true;
        let line = self.line;
        let outer = self.env.clone();
        self.cpp.push('{');
        let pos = self.cpp.len();
        self.lazy += 1;
        self.suite(indent, depth)?;
        self.lazy -= 1;
        self.env = outer.clone();
        let mut exits = self.exits;
        let mut any = false;
        let mut all = false;
        while self.indent == Some(indent) && self.token("except") {
            if all {
                return Err(self.error("except Error must be last"));
            }
            self.space();
            let kind = if self.peek() == ':' {
                "Error".into()
            } else {
                self.name()?
            };
            if !error_type(&kind) {
                return Err(self.error("Unknown error type"));
            }
            if !any {
                self.cpp.insert_str(pos, "try");
                write!(self.cpp,"catch(const std::exception& caught{line}){{auto err{line}=cel_catch(caught{line});").unwrap();
            } else {
                self.cpp.push_str("else ")
            }
            any = true;
            all = kind == "Error";
            if !all {
                let extra = if kind == "IOError" {
                    format!("||err{line}.kind==\"FileNotFoundError\"")
                } else {
                    String::new()
                };
                write!(self.cpp, "if(err{line}.kind==\"{kind}\"{extra})").unwrap();
            }
            self.space();
            if self.token("as") {
                let n = self.name()?;
                let ty = Error.intern()?;
                let slot = format!("err{line}");
                self.env.insert(
                    n,
                    Binding {
                        depth: depth + 1,
                        mutable: false,
                        ty,
                        value: Some(Value::runtime(ty, slot.clone())),
                        slot,
                    },
                );
            }
            self.narrow.clear();
            self.suite(indent, depth)?;
            exits &= self.exits;
            self.env = outer.clone();
        }
        if any {
            if !all {
                self.cpp.push_str("else throw;")
            }
            self.cpp.push('}')
        }
        if self.indent == Some(indent) && self.token("finally") {
            let start = self.cpp.len();
            let old = self.cleanup;
            self.cleanup = true;
            self.narrow.clear();
            let loops = std::mem::take(&mut self.loops);
            self.suite(indent, depth)?;
            self.loops = loops;
            self.cleanup = old;
            let body = self.cpp.split_off(start);
            self.cpp
                .insert_str(pos, &format!("auto cleanup{line}=cel_guard([&](){body});"));
        } else if !any {
            return Err(self.error("Expected except or finally"));
        }
        self.env = outer;
        self.exits = exits;
        self.cpp.push('}');
        Ok(())
    }
}
