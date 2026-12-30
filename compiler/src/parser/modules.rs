// Resolve imports once before signature indexing. Keep the parser's original
// tokens (including strings, local names and field names) and a line map.
use super::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) const CANVAS: &str = include_str!(concat!(env!("OUT_DIR"), "/api.txt"));
pub(super) const OBJECTS: &str = include_str!("../../../canvas/objects.txt");
const IO_API: &str = include_str!("../../io/api.txt");
const STANDARD: &str = include_str!("../standard.txt");
pub(crate) fn standard(name: &str) -> bool {
    matches!(
        name,
        "std.time"
            | "std.os"
            | "std.datetime"
            | "std.color"
            | "std.vector"
            | "std.matrix"
            | "std.uuid"
            | "std.random"
            | "std.log"
            | "std.regex"
    )
}
fn io_name(name: &str) -> bool {
    standard(name)
        || matches!(
            name,
            "std.fs" | "std.path" | "std.csv" | "std.json" | "std.toml"
        )
}
pub(super) fn io_rows(module: &str) -> impl Iterator<Item = &'static str> + '_ {
    IO_API
        .lines()
        .chain(STANDARD.lines())
        .filter_map(move |row| {
            let (prefix, sig) = row.split_once(' ')?;
            (module.strip_prefix("std.") == Some(prefix)).then_some(sig)
        })
}
pub(super) fn io_type(name: &str) -> Option<&'static str> {
    match name {
        "std.time" => Some("Timer"),
        "std.fs" => Some("File"),
        "std.json" => Some("Json"),
        "std.toml" => Some("Toml"),
        _ => None,
    }
}
const MATH: &str = "const PI = 3.141592653589793\nconst E = 2.718281828459045\n";
pub(super) const MATH_FNS: &[&str] = &[
    "sqrt", "sin", "cos", "tan", "floor", "ceil", "round", "exp", "log",
];
#[derive(Default)]
pub(super) struct Scope {
    pub(super) start: usize,
    path: String,
    pub(super) prefix: String,
    explicit: HashSet<String>,
    own: HashSet<String>,
    exports: BTreeMap<String, String>,
    names: BTreeMap<String, (String, String)>,
    namespaces: HashSet<String>,
    qualifiers: HashSet<String>,
    removed: HashMap<usize, String>,
    ambiguous: HashMap<String, Vec<String>>,
}
#[derive(Default)]
pub(crate) struct Modules {
    pub source: String,
    pub(super) scopes: Vec<Scope>,
    loaded: HashMap<PathBuf, usize>,
    stack: Vec<PathBuf>,
    lines: usize,
    root: PathBuf,
    overlay: Option<PathBuf>,
    pub(crate) io: BTreeMap<String, usize>,
    pub(crate) canvas: Option<usize>,
    pub(super) math: Option<usize>,
}
struct Import {
    line: usize,
    path: String,
    items: Vec<(String, String)>,
    alias: Option<String>,
}
fn err(line: usize, msg: impl std::fmt::Display) -> String {
    format!("{line}:1: E0001 · {msg}")
}
fn alias(s: &mut Parser) -> Result<Option<String>, String> {
    s.space();
    if !s.token("as") {
        return Ok(None);
    }
    let id = s.name()?;
    if reserved(&id) {
        return Err(s.error("Зарезервированное имя"));
    }
    Ok(Some(id))
}
fn scan(text: &str, scope: &mut Scope) -> Result<(Vec<Import>, String), String> {
    let mut s = Parser::new(text, &|_, _, _| {});
    s.has_shorthand = text.contains(":=");
    let mut imports = vec![];
    let mut rows: Vec<_> = text.split('\n').collect();
    s.advance(false)?;
    while let Some(indent) = s.indent {
        let line = s.line;
        let from = s.token("from");
        if from || s.token("import") {
            if indent != 0 {
                return Err(s.error("Импорт допустим только на уровне модуля"));
            }
            s.space();
            let mut path = String::new();
            while s.eat('.') {
                path.push('.')
            }
            if path.is_empty() || s.peek().is_alphabetic() || s.peek() == '_' {
                path += &s.name()?;
                while s.eat('.') {
                    path.push('.');
                    path += &s.name()?
                }
            }
            let mut imp = Import {
                line,
                path,
                items: vec![],
                alias: None,
            };
            if from {
                s.space();
                if !s.token("import") {
                    return Err(s.error("Ожидается import"));
                }
                s.space();
                if s.eat('*') {
                    imp.items.push(("*".into(), "*".into()))
                } else {
                    loop {
                        let name = s.name()?;
                        let local = alias(&mut s)?.unwrap_or_else(|| name.clone());
                        imp.items.push((name, local));
                        s.space();
                        if !s.eat(',') {
                            break;
                        }
                    }
                }
            } else {
                imp.alias = alias(&mut s)?;
            }
            imports.push(imp);
            rows[line - 1] = "";
            s.advance(true)?;
            continue;
        }
        if indent == 0 {
            let hidden = s.token("private") || s.token("internal");
            let marked = hidden || s.token("public");
            if marked {
                s.space();
                scope
                    .removed
                    .insert(line, rows[line - 1].chars().take(s.column - 1).collect());
                rows[line - 1] = &rows[line - 1][rows[line - 1]
                    .char_indices()
                    .nth(s.column - 1)
                    .map_or(rows[line - 1].len(), |x| x.0)..];
            }
            let unpack = s.shorthand() || s.token("var") || s.token("let");
            if unpack
                || ["func", "const", "struct", "enum"]
                    .iter()
                    .any(|k| s.token(k))
            {
                loop {
                    let name = s.name()?;
                    if reserved(&name) || name == "self" {
                        return Err(s.error("Зарезервированное имя"));
                    }
                    if !scope.own.insert(name.clone())
                        && scope.exports.contains_key(&name) == hidden
                        && name != "main"
                    {
                        return Err(s.error("Разная видимость одного имени"));
                    }
                    if !hidden && name != "main" && name != "_" {
                        scope
                            .exports
                            .insert(name.clone(), format!("{}{name}", scope.prefix));
                    }
                    s.space();
                    if !unpack || !s.eat(',') {
                        break;
                    }
                }
            } else if marked {
                return Err(s.error("Ожидается объявление"));
            }
        }
        s.skip_line()?;
    }
    Ok((imports, rows.join("\n")))
}
impl Modules {
    pub fn load(path: &Path, text: String, overlay: Option<PathBuf>) -> Result<Self, String> {
        let mut m = Self::default();
        if !["import", "from", "private", "public", "internal"]
            .iter()
            .any(|k| text.contains(k))
        {
            m.source = text;
            return Ok(m);
        }
        let file = path.canonicalize().map_err(|e| e.to_string())?;
        let dir = file.parent().unwrap();
        m.root = dir
            .ancestors()
            .find(|p| p.ends_with("src"))
            .unwrap_or(dir)
            .to_owned();
        m.overlay = overlay;
        m.visit(file, text, true)?;
        Ok(m)
    }
    fn visit(&mut self, file: PathBuf, text: String, entry: bool) -> Result<usize, String> {
        let path = if entry {
            file.file_name().unwrap().to_string_lossy().into_owned()
        } else {
            file.strip_prefix(&self.root)
                .unwrap_or(&file)
                .display()
                .to_string()
        };
        self.stack.push(file.clone());
        let mut scope = Scope {
            path: path.clone(),
            ..Default::default()
        };
        let text = text.trim_start_matches('\u{feff}');
        let (imports, body) = scan(text, &mut scope).map_err(|e| format!("{path}:{e}"))?;
        for imp in imports {
            let error = |msg: String| format!("{path}:{}", err(imp.line, msg));
            let name = &imp.path;
            let dots = name.len() - name.trim_start_matches('.').len();
            let tail = &name[dots..];
            let mut base = if dots == 0 {
                self.root.clone()
            } else {
                file.parent().unwrap().to_owned()
            };
            for _ in 1..dots {
                if !base.pop() {
                    return Err(error(format!("Модуль не найден: {name}")));
                }
            }
            let dep = if matches!(name.as_str(), "canvas" | "std.math") || io_name(name) {
                PathBuf::from(name)
            } else {
                let rel = tail.replace('.', "/") + ".cel";
                let mut target = base.join(&rel);
                if dots == 0 && !target.exists() {
                    target = file.parent().unwrap().join(rel)
                }
                target
                    .canonicalize()
                    .ok()
                    .filter(|p| p.is_file() && p.starts_with(&self.root))
                    .ok_or_else(|| error(format!("Модуль не найден: {name}")))?
            };
            if self.stack.contains(&dep) {
                let chain = self
                    .stack
                    .iter()
                    .chain([&dep])
                    .map(|p| {
                        p.strip_prefix(&self.root)
                            .unwrap_or(p)
                            .display()
                            .to_string()
                    })
                    .collect::<Vec<_>>()
                    .join(" → ");
                return Err(error(format!("Циклический импорт: {chain}")));
            }
            if self.stack.len() >= 64 {
                return Err(error("Слишком глубокая цепочка импортов".into()));
            }
            let id = if let Some(&id) = self.loaded.get(&dep) {
                id
            } else {
                let src = if io_name(name) {
                    format!("// {name}\n")
                } else if name == "canvas" {
                    String::from("// Canvas\n")
                } else if name == "std.math" {
                    MATH.to_owned()
                } else {
                    let saved = self
                        .overlay
                        .as_ref()
                        .map(|p| p.join(dep.strip_prefix(&self.root).unwrap()))
                        .filter(|p| p.is_file());
                    fs::read_to_string(saved.as_ref().unwrap_or(&dep))
                        .map_err(|e| error(format!("{name}: {e}")))?
                };
                self.visit(dep, src, false)?
            };
            let exports = &self.scopes[id].exports;
            if imp.items.is_empty() {
                let namespace = imp.alias.as_deref().unwrap_or(tail);
                let head = namespace.split('.').next().unwrap();
                if namespace.is_empty()
                    || reserved(head)
                    || scope.explicit.contains(head)
                    || scope.own.contains(head)
                    || !scope.namespaces.insert(namespace.to_owned())
                {
                    return Err(error(format!("Недопустимый импорт: {name}")));
                }
                scope.qualifiers.insert(namespace.into());
                for (i, _) in namespace.match_indices('.') {
                    scope.qualifiers.insert(namespace[..i].into());
                }
                for (key, sym) in exports {
                    scope
                        .names
                        .insert(format!("{namespace}.{key}"), (sym.clone(), name.clone()));
                }
            } else if imp.items[0].0 == "*" {
                for key in exports.keys() {
                    if scope.explicit.contains(key)
                        || scope.own.contains(key)
                        || scope
                            .names
                            .get(key)
                            .is_some_and(|(old, _)| old == &exports[key])
                    {
                        continue;
                    }
                    scope
                        .ambiguous
                        .entry(key.clone())
                        .or_default()
                        .push(name.clone());
                    scope
                        .names
                        .entry(key.clone())
                        .or_insert_with(|| (exports[key].clone(), name.clone()));
                }
            } else {
                for (key, local) in imp.items {
                    let sym = exports
                        .get(&key)
                        .ok_or_else(|| error(format!("Модуль {name} не экспортирует {key}")))?;
                    if scope.own.contains(&local)
                        || scope.qualifiers.contains(&local)
                        || scope.names.contains_key(&local) && !scope.ambiguous.contains_key(&local)
                    {
                        return Err(error(format!("{local} уже объявлена")));
                    }
                    scope
                        .names
                        .insert(local.clone(), (sym.clone(), name.clone()));
                    scope.ambiguous.remove(&local);
                    scope.explicit.insert(local);
                }
            }
        }
        self.stack.pop();
        let id = self.scopes.len();
        scope.start = self.lines;
        self.lines += body.lines().count().max(1);
        if !entry {
            scope.prefix = format!("#{id}:");
            if let Some(module) = file.to_str().filter(|m| io_name(m)) {
                self.io.insert(module.into(), id);
                for sig in io_rows(module) {
                    let name = sig.split_once('(').unwrap().0;
                    if !name.contains('.') {
                        scope.exports.insert(name.into(), name.into());
                    }
                }
                if let Some(t) = io_type(module) {
                    scope.exports.insert(t.into(), t.into());
                }
            }
            if file == Path::new("canvas") {
                self.canvas = Some(id);
                scope
                    .exports
                    .insert("mouse_position".into(), "mouse_position".into());
                for row in CANVAS.lines() {
                    let name = row.split_once('(').unwrap().0;
                    if name.contains('.') {
                        continue;
                    }
                    scope.exports.insert(name.into(), name.into());
                }
            }
            if file == Path::new("std.math") {
                self.math = Some(id);
                for f in MATH_FNS {
                    scope.exports.insert(f.to_string(), f.to_string());
                    scope.own.insert(f.to_string());
                }
            }
            for (k, v) in &mut scope.exports {
                *v = format!("{}{k}", scope.prefix)
            }
        }
        self.source.push_str(&body);
        if !body.ends_with('\n') {
            self.source.push('\n')
        }
        self.loaded.insert(file, id);
        self.scopes.push(scope);
        Ok(id)
    }
    pub fn offset(&self) -> usize {
        self.scopes.last().map_or(0, |s| s.start)
    }
    pub fn hints(&self) {
        // Index the first overload once per module, including aliased imports.
        let mut signatures = HashMap::new();
        for module in self.io.keys() {
            for row in io_rows(module) {
                signatures
                    .entry((module.as_str(), row.split_once('(').unwrap().0))
                    .or_insert(row);
            }
            if let Some(owner) = io_type(module) {
                println!("@object\t{owner}");
                for row in io_rows(module).filter(|r| r.starts_with(owner)) {
                    println!("@method\t{row}");
                }
            }
        }
        if self.canvas.is_some() {
            for row in CANVAS.lines() {
                signatures
                    .entry(("canvas", row.split_once('(').unwrap().0))
                    .or_insert(row);
            }
            for fields in OBJECTS.lines() {
                println!("@object\t{fields}")
            }
            println!("@method\tButton.onClick(handler:func) void");
            for method in CANVAS
                .lines()
                .filter(|m| m.split_once('(').unwrap().0.contains('.'))
            {
                println!("@method\t{method}")
            }
        }
        if let Some(s) = self.scopes.last() {
            for (key, (qualified, origin)) in &s.names {
                if s.ambiguous.get(key).is_some_and(|a| a.len() > 1) {
                    continue;
                }
                println!("@import\t{key}\t{origin}");
                if origin == "canvas" || io_name(origin) {
                    let symbol = qualified.split_once(':').unwrap().1;
                    if let Some(row) = signatures.get(&(origin.as_str(), symbol)) {
                        println!(
                            "@signature\t{key}\t{}",
                            row.replace(',', ", ").replace(':', ": ")
                        );
                    }
                }
            }
        }
    }
    // Only the editor needs this index. Reuse the resolved target of each
    // call so aliases and overloads point to the actual imported declaration.
    pub fn imported_help(&self, calls: &[(usize, usize, usize)]) {
        let offset = self.offset();
        if !calls
            .iter()
            .any(|&(line, _, target)| line > offset && target > 0 && target <= offset)
        {
            return;
        }
        let rows: Vec<_> = self.source.lines().take(offset).collect();
        let mut emitted = HashSet::new();
        for &(line, col, target) in calls {
            if line <= offset || target == 0 || target > rows.len() {
                continue;
            }
            let header = rows[target - 1].trim_start();
            let Some(declaration) = header
                .strip_prefix("func ")
                .or_else(|| header.strip_prefix("mut func "))
            else {
                continue;
            };
            if emitted.insert(target) {
                let index = self.scopes.partition_point(|s| s.start < target);
                let scope = &self.scopes[index - 1];
                let mut first = target - 1;
                while first > scope.start && rows[first - 1].trim_start().starts_with("///") {
                    first -= 1
                }
                // Do not send inline function bodies to the editor.
                let Some((parameters, rest)) = declaration.split_once(')') else {
                    continue;
                };
                let result = rest.split([':', '=']).next().unwrap_or("").trim_end();
                let declaration = format!("{parameters}){result}");
                let comments = rows[first..target - 1]
                    .iter()
                    .map(|s| s.trim_start()[3..].trim_start())
                    .collect::<Vec<_>>()
                    .join("\t");
                let path = scope.path.replace(['\t', '\r', '\n'], " ");
                println!(
                    "@definition\t{target}\t{path}\t{}\t{}\t{comments}",
                    target - scope.start,
                    declaration.replace('\t', " ")
                );
            }
            println!("@use\t{}\t{col}\t{target}", line - offset);
        }
    }
    pub fn original_line(&self, line: usize, row: &str) -> String {
        if let Some(s) = self.scopes.iter().rev().find(|s| s.start < line) {
            if let Some(prefix) = s.removed.get(&(line - s.start)) {
                return format!("{prefix}{row}");
            }
        }
        row.into()
    }
    pub fn location(&self, e: &str, analyze: bool) -> String {
        let Some((n, msg)) = e.split_once(':') else {
            return e.into();
        };
        let Ok(n) = n.parse::<usize>() else {
            return e.into();
        };
        let Some(s) = self.scopes.iter().rev().find(|s| s.start < n) else {
            return e.into();
        };
        let line = n - s.start;
        let mut msg = clean(msg);
        if let Some(skipped) = s.removed.get(&line) {
            if let Some((col, tail)) = msg.split_once(':') {
                if let Ok(col) = col.parse::<usize>() {
                    msg = format!("{}:{tail}", col + skipped.chars().count())
                }
            }
        }
        if s.prefix.is_empty() {
            format!("{line}:{msg}")
        } else if analyze {
            err(
                1,
                format!(
                    "{}:{line}:{}",
                    s.path,
                    msg.lines().next().unwrap_or_default()
                ),
            )
        } else {
            format!("{}:{line}:{msg}", s.path)
        }
    }
}
pub(crate) fn clean(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some((a, b)) = rest.split_once('#') {
        out += a;
        if let Some((_, end)) = b
            .split_once(':')
            .filter(|(id, _)| id.parse::<usize>().is_ok())
        {
            rest = end
        } else {
            out.push('#');
            rest = b
        }
    }
    out + rest
}
impl Parser<'_> {
    pub(super) fn scope(&self) -> Option<&Scope> {
        let scopes = &self.modules?.scopes;
        scopes.get(
            scopes
                .partition_point(|s| s.start < self.line)
                .checked_sub(1)?,
        )
    }
    pub(super) fn declared(&mut self) -> Result<String, String> {
        let n = self.name()?;
        Ok(match self.scope() {
            Some(s) if !s.prefix.is_empty() && n != "_" => format!("{}{n}", s.prefix),
            _ => n,
        })
    }
    pub(super) fn reference(&mut self) -> Result<String, String> {
        let mut n = self.name()?;
        let Some(s) = self.scope() else { return Ok(n) };
        if reserved(&n) || n == "self" || self.env.get(&n).is_some_and(|b| b.depth > 0) {
            return Ok(n);
        }
        if s.qualifiers.contains(&n) {
            loop {
                self.expect('.')?;
                n.push('.');
                n += &self.name()?;
                let s = self.scope().unwrap();
                if let Some((sym, _)) = s.names.get(&n) {
                    return Ok(sym.clone());
                }
                if !s.qualifiers.contains(&n) {
                    return Err(self.error(&format!("Неизвестное имя {n}")));
                }
            }
        }
        if let Some((sym, _)) = s.names.get(&n) {
            if let Some(origins) = s.ambiguous.get(&n) {
                if !s.own.contains(&n) && origins.len() > 1 {
                    return Err(self.error(&format!(
                        "Неоднозначный импорт {n}: {}. Используйте from … import {n}",
                        origins.join(", ")
                    )));
                }
                if !s.own.contains(&n) {
                    return Ok(sym.clone());
                }
            } else {
                return Ok(sym.clone());
            }
        }
        if crate::math::builtin(&n)
            || crate::math::range(&n).is_some()
            || matches!(
                n.as_str(),
                "unit"
                    | "type"
                    | "PI"
                    | "E"
                    | "TAU"
                    | "NAN"
                    | "INF"
                    | "lerp"
                    | "clamp"
                    | "rgba"
                    | "rgb"
                    | "hsl"
                    | "hsv"
                    | "smoothstep"
                    | "wrap"
                    | "move_towards"
                    | "smooth_damp"
                    | "remap"
                    | "inverse_lerp"
                    | "ping_pong"
                    | "approximately"
            )
        {
            return Ok(n);
        }
        if !s.prefix.is_empty() && !matches!(n.as_str(), "Option" | "Result" | "Error") {
            return Ok(format!("{}{n}", s.prefix));
        }
        Ok(n)
    }
}
