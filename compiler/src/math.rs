//! Static native math types, dimensions and bounded scalar aliases.
use crate::value::{Type, Value};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
};
pub const F: Type = Type::F(64);
pub const I: Type = Type::I(64);
#[derive(Clone)]
pub struct Unit {
    dim: BTreeMap<String, i32>,
    pub scale: f64,
}
impl Unit {
    fn base(d: &str, scale: f64) -> Self {
        Self {
            dim: BTreeMap::from([(d.to_string(), 1)]),
            scale,
        }
    }
}
#[derive(Default)]
struct Registry {
    units: HashMap<String, Unit>,
    ranges: HashMap<String, (Type, String, String)>,
}
thread_local! {static REG:RefCell<Registry>=RefCell::new(Registry::default());}
pub fn reset() {
    let mut r = Registry::default();
    for (dimension, group) in [
        ("distance", "mm:0.001 cm:0.01 m:1 km:1000"),
        ("time", "ns:1e-9 us:1e-6 ms:0.001 s:1 min:60 h:3600"),
        ("mass", "mg:1e-6 g:0.001 kg:1 t:1000"),
        ("angle", "deg:0.017453292519943295 rad:1"),
        (
            "bytes",
            "B:1 KB:1000 MB:1e6 GB:1e9 KiB:1024 MiB:1048576 GiB:1073741824",
        ),
        ("pixel", "px:1"),
        ("frequency", "Hz:1 kHz:1000 MHz:1e6 GHz:1e9"),
    ] {
        for item in group.split_whitespace() {
            let (n, s) = item.split_once(':').unwrap();
            let mut u = Unit::base(dimension, s.parse().unwrap());
            if dimension == "frequency" {
                u.dim = BTreeMap::from([("time".into(), -1)]);
            }
            r.units.insert(n.into(), u);
        }
    }
    REG.with(|x| *x.borrow_mut() = r);
}
pub fn unit(n: &str) -> Option<Unit> {
    REG.with(|r| r.borrow().units.get(n).cloned())
}
pub fn range(n: &str) -> Option<(Type, String, String)> {
    REG.with(|r| r.borrow().ranges.get(n).cloned())
}
pub fn declare(name: &str, spec: Option<&str>, bounded: bool) -> Result<(), String> {
    if unit(name).is_some() || range(name).is_some() || Type::named(name).is_some() || builtin(name)
    {
        return Err(format!("Duplicate type {name}"));
    }
    if bounded {
        let (t, b) = spec
            .and_then(|s| s.strip_suffix(']'))
            .and_then(|s| s.split_once('['))
            .ok_or("Expected int[min..=max] or float[min..=max]")?;
        let base = match t {
            "int" => I,
            "float" => F,
            _ => return Err("Invalid range type".into()),
        };
        let (l, h) = b.split_once("..=").ok_or("Expected inclusive range")?;
        let (l, h) = (Value::number(l)?.cast(base)?, Value::number(h)?.cast(base)?);
        if l.compare(">", &h) != Some(false) {
            return Err("Reversed interval".into());
        }
        REG.with(|r| {
            r.borrow_mut()
                .ranges
                .insert(name.into(), (base, l.show(), h.show()))
        });
    } else {
        let u = if let Some(s) = spec {
            let (v, mut u) = split(s).ok_or("Expected a scaled unit")?;
            u.scale *= v.parse::<f64>().map_err(|_| "Invalid scale")?;
            if !u.scale.is_finite() || u.scale <= 0. {
                return Err("Invalid unit scale".into());
            }
            u
        } else {
            Unit::base(&format!("user:{name}"), 1.)
        };
        REG.with(|r| r.borrow_mut().units.insert(name.into(), u));
    }
    Ok(())
}
fn split(s: &str) -> Option<(&str, Unit)> {
    for (i, c) in s.char_indices() {
        if i > 0 && c.is_alphabetic() {
            if let Some(u) = unit(&s[i..]) {
                return Some((&s[..i], u));
            }
        }
    }
    None
}
pub fn literal(s: &str) -> Option<Result<Value, String>> {
    if s.starts_with("0x") || s.starts_with("-0x") {
        return None;
    }
    let (v, _) = split(s)?;
    let t = ty(&s[v.len()..]);
    Some(Value::number(v).and_then(|x| x.cast(F)).map(|x| {
        let mut q = quantity(t, x.emit());
        q.constant = true;
        q
    }))
}
pub fn builtin(n: &str) -> bool {
    matches!(
        n,
        "vec2"
            | "vec3"
            | "vec4"
            | "ivec2"
            | "ivec3"
            | "ivec4"
            | "mat2"
            | "mat3"
            | "mat4"
            | "quat"
            | "color"
            | "Rect"
            | "Circle"
            | "AABB"
            | "Sphere"
            | "Ray"
            | "Plane"
            | "Transform2D"
            | "Transform3D"
    )
}
pub fn ty(n: &str) -> Type {
    Type::declared(&format!("@{n}"))
}
pub fn name(t: Type) -> Option<String> {
    if !matches!(t, Type::Named(_)) {
        return None;
    }
    Some(t.label().strip_prefix('@')?.into())
}
pub fn native(n: &str) -> String {
    if let Some((base, ..)) = range(n) {
        return base.native();
    }
    if builtin(n) {
        format!("cel_nm::{n}")
    } else {
        format!(
            "cel_nm::Q<{}>",
            n.bytes()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(",")
        )
    }
}
fn quantity(t: Type, s: String) -> Value {
    Value::runtime(t, format!("{}{{{s}}}", t.native()))
}
pub fn cast(v: &Value, t: Type) -> Option<Result<Value, String>> {
    let to = name(t);
    let src = name(v.ty);
    if let Some((base, l, h)) = to.as_ref().and_then(|n| range(n)) {
        return Some(v.cast(base).and_then(|x| {
            let lo = Value::number(&l)?.cast(base)?;
            let hi = Value::number(&h)?.cast(base)?;
            if x.compare("<", &lo) == Some(true) || x.compare(">", &hi) == Some(true) {
                return Err(format!("Outside range {l}..={h}"));
            }
            let code = if x.constant && x.code.is_none() {
                x.emit()
            } else {
                format!(
                    "cel_nm::check<{}>({},{},{})",
                    base.native(),
                    x.emit(),
                    lo.emit(),
                    hi.emit()
                )
            };
            Ok(Value::runtime(t, code))
        }));
    }
    let s = src?;
    if let Some((base, ..)) = range(&s) {
        return Some(Value::runtime(base, v.emit()).cast(t));
    }
    if s == "color" && t == I {
        return Some(Ok(Value::runtime(I, format!("({}).packed()", v.emit()))));
    }
    let a = unit(&s)?;
    let d = to?;
    let b = unit(&d)?;
    Some(if a.dim != b.dim {
        Err(format!("E0412 · Incompatible units {s} and {d}"))
    } else {
        Ok(quantity(
            t,
            format!("({}).v*{:?}", v.emit(), a.scale / b.scale),
        ))
    })
}
pub fn scalar(v: &Value) -> Value {
    if let Some((base, ..)) = name(v.ty).and_then(|n| range(&n)) {
        Value::runtime(base, v.emit())
    } else {
        v.clone()
    }
}
pub fn binary(l: &Value, op: &str, r: &Value) -> Result<Value, String> {
    let (a, b) = (scalar(l), scalar(r));
    if a.ty != l.ty || b.ty != r.ty {
        return a.binary(op, &b);
    }
    let x = name(a.ty).unwrap_or_default();
    let y = name(b.ty).unwrap_or_default();
    let (u, v) = (unit(&x), unit(&y));
    if u.is_some() || v.is_some() {
        if matches!(op, "+" | "-") && u.is_some() && v.is_some() {
            return Ok(quantity(
                a.ty,
                format!("({}).v{op}({}).v", a.emit(), b.cast(a.ty)?.emit()),
            ));
        }
        if matches!(op, "*" | "/") {
            let operand = |w: &Value, q: bool| -> Result<String, String> {
                if q {
                    Ok(format!("({}).v", w.emit()))
                } else {
                    Ok(w.cast(F)?.emit())
                }
            };
            let code = if op == "/" {
                format!(
                    "cel_nm::divide({},{})",
                    operand(&a, u.is_some())?,
                    operand(&b, v.is_some())?
                )
            } else {
                format!(
                    "({}{op}{})",
                    operand(&a, u.is_some())?,
                    operand(&b, v.is_some())?
                )
            };
            if v.is_none() {
                return Ok(quantity(a.ty, code));
            }
            if u.is_none() && op == "*" {
                return Ok(quantity(b.ty, code));
            }
            let mut dim = u.unwrap_or_else(|| Unit {
                dim: BTreeMap::new(),
                scale: 1.,
            });
            let rhs = v.unwrap();
            let sign = if op == "*" { 1 } else { -1 };
            for (k, e) in rhs.dim {
                *dim.dim.entry(k).or_default() += sign * e;
            }
            dim.dim.retain(|_, e| *e != 0);
            dim.scale *= rhs.scale.powi(sign);
            if dim.dim.is_empty() {
                return Ok(Value::runtime(F, format!("({code}*{:?})", dim.scale)));
            }
            let n = format!(
                "{}{op}{}",
                if x.is_empty() { "1" } else { &x },
                if y.contains(['*', '/']) {
                    format!("({y})")
                } else {
                    y
                }
            );
            if n.len() > 120 || !dim.scale.is_finite() || dim.scale == 0. {
                return Err("Unit expression too complex".into());
            }
            REG.with(|r| r.borrow_mut().units.insert(n.clone(), dim));
            return Ok(quantity(ty(&n), code));
        }
        return Err(format!("E0412 · Incompatible units {x} and {y}"));
    }
    let vector = |n: &str| n.starts_with("vec") || n.starts_with("ivec");
    let (t, left, right) = if x == y
        && ((vector(&x) && matches!(op, "+" | "-")) || (x.starts_with("mat") && op == "*"))
    {
        (a.ty, a.emit(), b.emit())
    } else if vector(&x) && (op == "*" || op == "/" && x.starts_with("vec")) {
        (
            a.ty,
            a.emit(),
            b.cast(if x.starts_with('i') { I } else { F })?.emit(),
        )
    } else if vector(&y) && x.is_empty() && op == "*" {
        (
            b.ty,
            a.cast(if y.starts_with('i') { I } else { F })?.emit(),
            b.emit(),
        )
    } else if op == "*" && x.starts_with("mat") && y == x.replace("mat", "vec") {
        (b.ty, a.emit(), b.emit())
    } else {
        return Err(format!(
            "Unsupported {} {op} {}",
            a.ty.label(),
            b.ty.label()
        ));
    };
    Ok(Value::runtime(t, format!("({left}{op}{right})")))
}
