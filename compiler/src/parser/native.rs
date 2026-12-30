use super::*;
use crate::math::{self, name, ty, F, I};
impl Parser<'_> {
    pub(super) fn math_atom(&mut self, id: &str, depth: u32) -> Result<Option<Value>, String> {
        if !self.env.contains_key(id) && !self.records.contains_key(id) {
            let c = match id {
                "PI" => "3.141592653589793",
                "TAU" => "6.283185307179586",
                "E" => "2.718281828459045",
                "INF" => "INFINITY",
                "NAN" => "NAN",
                _ => "",
            };
            if !c.is_empty() {
                let mut v = Value::runtime(F, format!("f64({c})"));
                v.constant = true;
                return Ok(Some(v));
            }
            if math::builtin(id) && self.eat('.') {
                let n = self.name()?;
                self.space();
                if self.peek() == '(' {
                    let (out, code) = self.call(&format!("{id}.{n}"), depth)?;
                    if let Output::Typed(t) = out {
                        return Ok(Some(Value::runtime(t, code)));
                    }
                }
                let code = if id == "color" {
                    let hex = match n.as_str() {
                        "RED" => "FF0000",
                        "BLUE" => "0000FF",
                        "WHITE" => "FFFFFF",
                        "BLACK" => "000000",
                        "GREEN" => "00FF00",
                        "YELLOW" => "FFFF00",
                        "PURPLE" => "8B5CF6",
                        "TRANSPARENT" => "00000000",
                        _ => return Err(self.error("Unknown color")),
                    };
                    format!("cel_nm::hex(\"#{hex}\")")
                } else if id.contains("vec") {
                    let size = id.as_bytes().last().unwrap() - b'0';
                    let mut a = vec!["0"; size as usize];
                    match n.as_str() {
                        "ZERO" => (),
                        "ONE" => a.fill("1"),
                        "UP" => a[1] = if size == 2 { "-1" } else { "1" },
                        "DOWN" => a[1] = if size == 2 { "1" } else { "-1" },
                        "LEFT" => a[0] = "-1",
                        "RIGHT" => a[0] = "1",
                        "FORWARD" if size >= 3 => a[2] = "-1",
                        "BACK" if size >= 3 => a[2] = "1",
                        _ => return Err(self.error("Unknown vector direction")),
                    }
                    format!("cel_nm::{id}({})", a.join(","))
                } else {
                    return Err(self.error("Unknown math constant"));
                };
                let mut v = Value::runtime(ty(id), code);
                v.constant = true;
                return Ok(Some(v));
            }
        }
        Ok(None)
    }
    pub(super) fn math_member(&mut self, v: Value, n: &str, d: u32) -> Result<Value, String> {
        let id = name(v.ty).unwrap();
        let x = v.emit();
        if math::unit(&id).is_some() {
            if n == "value" {
                return Ok(Value::runtime(F, format!("({x}).v")));
            }
            if n == "to" {
                self.expect('(')?;
                let dest = self.name()?;
                self.expect(')')?;
                if math::unit(&dest).is_none() {
                    return Err(self.error("Unknown unit"));
                }
                return v.cast(ty(&dest)).map_err(|e| self.error(&e));
            }
        }
        if self.peek() == '(' {
            let (out, code) = self.call_on(&format!("{id}::{n}"), d, Some(v))?;
            if let Output::Typed(t) = out {
                return Ok(Value::runtime(t, code));
            }
        }
        if math::builtin(&id) && id.contains("vec") && n.len() <= 4 {
            let size = (id.as_bytes().last().unwrap() - 48) as usize;
            let idx = n
                .chars()
                .map(|c| {
                    "xyzw"[..size]
                        .find(c)
                        .map(|i| i.to_string())
                        .ok_or_else(|| self.error("Invalid vector component"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            if idx.len() == 1 {
                return Ok(Value::runtime(
                    if id.starts_with('i') { I } else { F },
                    format!("({x})[{}]", idx[0]),
                ));
            }
            return Ok(Value::runtime(
                ty(&format!("{}{}", &id[..id.len() - 1], n.len())),
                format!("({x}).swizzle<{}>()", idx.join(",")),
            ));
        }
        if id == "color" && n.len() == 1 && "rgba".contains(n) {
            return Ok(Value::runtime(F, format!("({x}).{n}")));
        }
        Err(self.error(&format!("Unknown member {id}.{n}")))
    }
    pub(super) fn math_call(
        &self,
        id: &str,
        args: &[(Option<String>, Value)],
    ) -> Result<Option<(Output, String)>, String> {
        let (owner, method, instance) = if let Some((o, n)) = id.split_once("::") {
            (o, n, true)
        } else if let Some((o, n)) = id.split_once('.') {
            (o, n, false)
        } else {
            ("", id, false)
        };
        let mut raw = args.iter().map(|(_, v)| v).collect::<Vec<_>>();
        let receiver = if instance { Some(raw.remove(0)) } else { None };
        if !owner.is_empty() && !math::builtin(owner) {
            return Ok(None);
        }
        let vector = owner.contains("vec");
        let mat = owner.starts_with("mat") || owner.starts_with("Transform");
        let vec = if owner == "Transform2D" || owner == "mat3" {
            "vec2"
        } else {
            "vec3"
        };
        let mut callee = if let Some(v) = receiver {
            format!("({}).{method}", v.emit())
        } else {
            format!("cel_nm::{}", id.replace('.', "::"))
        };
        let mut braces = false;
        let (ret, spec) = match (owner, method, instance) {
            ("", n, false) if n.contains("vec") && math::builtin(n) => {
                let c = if n.starts_with('i') { "i" } else { "f" };
                let size = (n.as_bytes().last().unwrap() - 48) as usize;
                return self
                    .native_call(ty(n), &vec![c; size], &raw, callee, false)
                    .map(Some);
            }
            ("", "color", _) => {
                callee = "cel_nm::hex".into();
                ("color", "s")
            }
            ("", "rgb", _) => ("color", "i i i"),
            ("", "rgba", _) => ("color", "i i i f"),
            ("", "hsl" | "hsv", _) => ("color", "f f f"),
            ("", "clamp" | "lerp" | "inverse_lerp" | "smoothstep" | "move_towards" | "wrap", _) => {
                ("f", "f f f")
            }
            ("", "smooth_damp", _) => ("f", "f f f f"),
            ("", "remap", _) => ("f", "f f f f f"),
            ("", "ping_pong", _) => ("f", "f f"),
            ("", "approximately", _) => ("b", if raw.len() == 2 { "f f" } else { "f f f" }),
            ("", "Rect", _) => {
                callee = "cel_nm::rect".into();
                ("Rect", "f f f f")
            }
            ("", n @ ("Circle" | "Sphere" | "Ray" | "Plane" | "AABB"), _) => {
                braces = true;
                (
                    n,
                    match n {
                        "Circle" => "vec2 f",
                        "Sphere" | "Plane" => "vec3 f",
                        _ => "vec3 vec3",
                    },
                )
            }
            ("Rect" | "Circle", "contains", true) => ("b", "vec2"),
            ("AABB" | "Sphere", "contains", true) => ("b", "vec3"),
            ("Rect" | "Circle" | "AABB" | "Sphere", "intersects", true) => ("b", "self"),
            ("Ray", "at", true) => ("vec3", "f"),
            ("Plane", "distance_to", true) => ("f", "vec3"),
            ("color", "lighter" | "darker" | "with_alpha", true) => ("color", "f"),
            ("color", "mix", true) => ("color", "color f"),
            ("color", "inverted", true) => ("color", ""),
            ("color", "to_hex", true) => ("s", ""),
            ("quat", "euler", false) => ("quat", "a a a"),
            ("quat", "look_at", false) => ("quat", "vec3"),
            ("quat", "slerp", true) => ("quat", "quat f"),
            ("quat", "rotate", true) => ("vec3", "vec3"),
            (_, "length" | "length_squared", true) if vector => ("f", ""),
            (_, "dot" | "distance_to" | "angle_to", true) if vector => ("f", "self"),
            ("vec3", "cross", true) => (owner, "self"),
            ("vec2", "rotated", true) => (owner, "a"),
            ("vec3", "rotated", true) => (owner, "vec3 a"),
            (_, "normalized", true) if owner.starts_with("vec") => (owner, ""),
            (_, "reflect" | "direction_to", true) if owner.starts_with("vec") => (owner, "self"),
            (_, "lerp" | "move_towards", true) if owner.starts_with("vec") => (owner, "self f"),
            (_, "limit_length", true) if owner.starts_with("vec") => (owner, "f"),
            (_, "clamp", true) if owner.starts_with("vec") => (owner, "self self"),
            (_, "identity", false) if mat => (owner, ""),
            (_, "translate" | "scale", false) if mat && owner != "mat2" => (owner, vec),
            (_, "rotate", false) if mat => (owner, "a"),
            ("mat4" | "Transform3D", "rotate_x" | "rotate_y" | "rotate_z", false) => (owner, "a"),
            ("mat4", "perspective", false) => (owner, "a f f f"),
            ("mat4", "orthographic", false) => (owner, "f f f f f f"),
            ("mat4", "look_at", false) => (owner, "vec3 vec3 vec3"),
            (_, "transform", true) if mat && owner != "mat2" => (vec, vec),
            (_, "inverse" | "transposed", true) if mat => (owner, ""),
            (_, "determinant", true) if mat => ("f", ""),
            _ => return Ok(None),
        };
        let ret = match ret {
            "f" => F,
            "s" => Type::Str,
            "b" => Type::Bool,
            _ => ty(ret),
        };
        let spec = spec
            .split_whitespace()
            .map(|s| if s == "self" { owner } else { s })
            .collect::<Vec<_>>();
        self.native_call(ret, &spec, &raw, callee, braces).map(Some)
    }
    fn native_call(
        &self,
        t: Type,
        spec: &[&str],
        values: &[&Value],
        callee: String,
        braces: bool,
    ) -> Result<(Output, String), String> {
        if spec.len() != values.len() {
            return Err(self.error(&format!("Expected {} arguments", spec.len())));
        }
        let mut parts = vec![];
        for (&s, v) in spec.iter().zip(values) {
            let kind = match s {
                "f" | "a" => F,
                "i" => I,
                "s" => Type::Str,
                _ => ty(s),
            };
            let code = if s == "a" && name(v.ty).is_some_and(|n| math::unit(&n).is_some()) {
                format!(
                    "({}).v",
                    v.cast(ty("rad")).map_err(|e| self.error(&e))?.emit()
                )
            } else if kind == F && !v.constant && matches!(v.ty, Type::I(_) | Type::U(_)) {
                format!("exact<f64>({})", v.emit())
            } else {
                v.cast(kind).map_err(|e| self.error(&e))?.emit()
            };
            parts.push(code);
        }
        // Preserve source evaluation order, including calls which change globals.
        if !braces && parts.len() > 1 {
            let setup = parts
                .iter()
                .enumerate()
                .map(|(i, v)| format!("auto nm_arg_{i}={v};"))
                .collect::<String>();
            let items = (0..parts.len())
                .map(|i| format!("nm_arg_{i}"))
                .collect::<Vec<_>>()
                .join(",");
            return Ok((
                Output::Typed(t),
                format!("([&](){{{setup}return {callee}({items});}}())"),
            ));
        }
        let list = parts.join(",");
        Ok((
            Output::Typed(t),
            if braces {
                format!("{callee}{{{list}}}")
            } else {
                format!("{callee}({list})")
            },
        ))
    }
}
