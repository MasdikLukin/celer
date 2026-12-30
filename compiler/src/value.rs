//! Typed constants and native expressions.
mod collections;
pub use collections::Kind;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Type {
    I(u32),
    U(u32),
    F(u32),
    Bool,
    Char,
    Str,
    Group(usize),
    Named(usize),
    Any,
}
use Type::*;
thread_local! {static NAMES:std::cell::RefCell<Vec<String>>=const {std::cell::RefCell::new(Vec::new())};}
impl Type {
    pub fn declared(name: &str) -> Self {
        NAMES.with(|n| {
            let mut names = n.borrow_mut();
            let id = names.iter().position(|s| s == name).unwrap_or_else(|| {
                names.push(name.to_owned());
                names.len() - 1
            });
            Named(id)
        })
    }
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "int" => I(64),
            "uint" => U(64),
            "byte" => U(8),
            "float" | "f64" => F(64),
            "f32" => F(32),
            "bool" => Bool,
            "char" => Char,
            "str" => Str,
            _ => {
                let mut chars = name.chars();
                let prefix = chars.next()?;
                let bits = chars.as_str().parse().ok()?;
                if !matches!(bits, 8 | 16 | 32 | 64 | 128) || bits.to_string() != chars.as_str() {
                    return None;
                }
                match prefix {
                    'i' => I(bits),
                    'u' => U(bits),
                    _ => return None,
                }
            }
        })
    }
    pub fn native(self) -> String {
        if let Named(id) = self {
            if let Some(n) = crate::math::name(self) {
                return crate::math::native(&n);
            }
            return format!("cel_type{id}");
        }
        if let Group(id) = self {
            return Self::compound_name(id, true);
        }
        if self == Any {
            return "cel_any".into();
        }
        if matches!(self, Char | Str) {
            "str".into()
        } else {
            self.label()
        }
    }
    pub fn label(self) -> String {
        match self {
            Named(id) => NAMES.with(|n| n.borrow()[id].clone()),
            Group(id) => Self::compound_name(id, false),
            I(n) => format!("i{n}"),
            U(n) => format!("u{n}"),
            F(n) => format!("f{n}"),
            _ => format!("{self:?}").to_lowercase(),
        }
    }
}
#[derive(Clone, Debug)]
enum Data {
    Signed(i128),
    Unsigned(u128),
    Real(f64),
    Text(String),
    Logical(bool),
}
use Data::*;
#[derive(Clone, Debug)]
pub struct Value {
    pub ty: Type,
    data: Data,
    pub constant: bool,
    pub percent: bool,
    pub code: Option<String>,
}
type Res = Result<Value, String>;
const OVER: &str = "Переполнение целого числа";
impl Value {
    fn new(ty: Type, data: Data) -> Self {
        Self {
            ty,
            data,
            percent: false,
            constant: true,
            code: None,
        }
    }
    pub fn text(s: String, ty: Type) -> Self {
        Self::new(ty, Text(s))
    }
    pub fn boolean(b: bool) -> Self {
        Self::new(Bool, Logical(b))
    }
    pub fn known_i64(&self) -> Option<i64> {
        if self.code.is_some() {
            return None;
        }
        match self.data {
            Signed(x) => i64::try_from(x).ok(),
            Unsigned(x) => i64::try_from(x).ok(),
            _ => None,
        }
    }
    pub fn emit(&self) -> String {
        if let Some(code) = &self.code {
            return code.clone();
        }
        let t = self.ty.native();
        match &self.data {
            Text(s) => format!(
                "str(\"{}\")",
                s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>()
            ),
            Logical(b) => b.to_string(),
            Real(x) if x.is_nan() => format!("{t}(NAN)"),
            Real(x) if x.is_infinite() => {
                format!("{t}({}INFINITY)", if *x < 0.0 { "-" } else { "" })
            }
            Real(_) => format!("{t}({})", self.show()),
            _ => {
                let bits = match self.data {
                    Signed(x) => x as u128,
                    Unsigned(x) => x,
                    _ => unreachable!(),
                };
                format!("{t}((u128({}ULL)<<64)|{}ULL)", bits >> 64, bits as u64)
            }
        }
    }
    // Payloads are only read for constants. Dynamic values carry a typed expression.
    pub fn runtime(ty: Type, code: String) -> Self {
        let data = match ty {
            I(_) => Signed(1),
            U(_) => Unsigned(1),
            F(_) => Real(1.),
            Bool => Logical(false),
            Str | Char | Group(_) | Named(_) | Any => Text(String::new()),
        };
        Self {
            ty,
            data,
            percent: false,
            constant: false,
            code: Some(code),
        }
    }
    pub fn truth(&self) -> Option<bool> {
        if let Logical(x) = self.data {
            if self.constant && self.code.is_none() {
                return Some(x);
            }
        }
        None
    }
    pub fn compare(&self, op: &str, r: &Self) -> Option<bool> {
        if !(self.constant && r.constant) || self.code.is_some() || r.code.is_some() {
            return None;
        }
        use std::cmp::Ordering::*;
        let order = match (&self.data, &r.data) {
            (Signed(x), Signed(y)) => x.partial_cmp(y),
            (Unsigned(x), Unsigned(y)) => x.partial_cmp(y),
            (Real(x), Real(y)) => x.partial_cmp(y),
            (Logical(x), Logical(y)) => x.partial_cmp(y),
            (Text(x), Text(y)) => x.partial_cmp(y),
            _ => return None,
        };
        Some(match op {
            "==" => order == Some(Equal),
            "!=" => order != Some(Equal),
            "<" => order == Some(Less),
            ">" => order == Some(Greater),
            "<=" => matches!(order, Some(Less | Equal)),
            _ => matches!(order, Some(Greater | Equal)),
        })
    }
    pub fn show(&self) -> String {
        match &self.data {
            Signed(n) => n.to_string(),
            Unsigned(n) => n.to_string(),
            Real(x) if self.ty == F(32) => format!("{:?}", *x as f32),
            Real(x) => format!("{x:?}"),
            Text(s) => s.clone(),
            Logical(b) => b.to_string(),
        }
    }
    fn checked(ty: Type, data: Data) -> Res {
        let data = match (ty, data) {
            (I(n), Signed(x)) if x.leading_zeros().max(x.leading_ones()) > 128 - n => Signed(x),
            (U(n), Unsigned(x)) if x.leading_zeros() >= 128 - n => Unsigned(x),
            (F(32), Real(x)) => Real((x as f32) as f64),
            (F(64), Real(x)) => Real(x),
            _ => return Err(format!("{OVER} ({})", ty.label())),
        };
        Ok(Self::new(ty, data))
    }
    pub fn number(raw: &str) -> Res {
        let neg = raw.starts_with('-');
        let s = raw.trim_start_matches('-');
        let (base, mut digits) = match s.get(..2) {
            Some("0x") => (16, &s[2..]),
            Some("0b") => (2, &s[2..]),
            Some("0o") => (8, &s[2..]),
            _ => (10, s),
        };
        let mut suffix = None;
        if let Some(i) = digits.find(|c| c == 'i' || c == 'u' || (base == 10 && c == 'f')) {
            suffix = Some(Type::named(&digits[i..]).ok_or("Неизвестный числовой суффикс")?);
            digits = &digits[..i]
        }
        if digits.split('_').any(|part| {
            part.is_empty()
                || !part.starts_with(|c: char| c.is_digit(base))
                || !part.ends_with(|c: char| c.is_digit(base))
        }) {
            return Err("Некорректный числовой литерал".into());
        }
        let clean = digits.replace('_', "");
        let bad = "Некорректное число или выход за диапазон";
        if base == 10 && (clean.contains(['.', 'e', 'E']) || matches!(suffix, Some(F(_)))) {
            let ty = suffix.unwrap_or(F(64));
            if !matches!(ty, F(_)) {
                return Err(bad.into());
            }
            let x = clean.parse::<f64>().map_err(|_| bad)?;
            if !x.is_finite() || ty == F(32) && !(x as f32).is_finite() {
                return Err(bad.into());
            }
            return Self::checked(ty, Real(if neg { -x } else { x }));
        }
        let n = u128::from_str_radix(&clean, base).map_err(|_| bad)?;
        let ty = suffix.unwrap_or(I(64));
        match ty {
            U(_) if !neg => Self::checked(ty, Unsigned(n)),
            I(_) => {
                let x = if neg && n == 1 << 127 {
                    i128::MIN
                } else {
                    let x = i128::try_from(n).map_err(|_| OVER)?;
                    if neg {
                        -x
                    } else {
                        x
                    }
                };
                Self::checked(ty, Signed(x))
            }
            _ => Err(bad.into()),
        }
    }
    pub fn cast(&self, to: Type) -> Res {
        if self.ty == to {
            return Ok(self.clone());
        }
        if let Some(t) = to.optional() {
            let x = if self.ty.kind() == Some(Kind::Null) {
                String::new()
            } else {
                self.cast(t)?.emit()
            };
            return Ok(Self::runtime(to, format!("{}{{{x}}}", to.native())));
        }
        if let Some(v) = crate::math::cast(self, to) {
            return v;
        }
        if to == Any && !matches!(self.ty, Group(_) | Named(_)) {
            return Ok(Self::runtime(Any, format!("cel_any({})", self.emit())));
        }
        let fail = || {
            format!(
                "Нельзя преобразовать {} в {} без потери точности",
                self.ty.label(),
                to.label()
            )
        };
        let wide = matches!((self.ty,to),(I(a),I(b))|(U(a),U(b))|(U(a),I(b))|(F(a),F(b)) if a<b);
        let data = match (&self.data, to) {
            (Signed(x), I(_)) if wide || self.constant => Signed(*x),
            (Unsigned(x), U(_)) if wide || self.constant => Unsigned(*x),
            (Signed(x), U(_)) if self.constant && *x >= 0 => Unsigned(*x as u128),
            (Unsigned(x), I(_)) if wide || self.constant => {
                Signed(i128::try_from(*x).map_err(|_| fail())?)
            }
            (Real(x), F(n)) if wide || self.constant && n == 32 && (*x as f32) as f64 == *x => {
                Real(*x)
            }
            (Signed(_) | Unsigned(_), F(n)) => {
                let (size, mag, x) = match self.data {
                    Signed(i) => (
                        if let I(b) = self.ty { b - 1 } else { 128 },
                        i.unsigned_abs(),
                        i as f64,
                    ),
                    Unsigned(i) => (if let U(b) = self.ty { b } else { 128 }, i, i as f64),
                    _ => unreachable!(),
                };
                let precision = if n == 32 { 24 } else { 53 };
                if size > precision
                    && (!self.constant
                        || 128 - mag.leading_zeros() > precision + mag.trailing_zeros())
                {
                    return Err(fail());
                }
                Real(x)
            }
            _ => return Err(fail()),
        };
        if self.code.is_some() {
            return Ok(Self::runtime(
                to,
                format!("{}({})", to.native(), self.emit()),
            ));
        }
        let mut val = Self::checked(to, data)?;
        val.constant = self.constant;
        Ok(val)
    }
    pub fn unary(mut self, negative: bool) -> Res {
        if let Some(n) = crate::math::name(self.ty) {
            if crate::math::builtin(&n) && n.contains("vec") {
                return Ok(if negative {
                    Self::runtime(self.ty, format!("(-{})", self.emit()))
                } else {
                    self
                });
            }
            if crate::math::unit(&n).is_some() {
                return self.binary("*", &Value::number(if negative { "-1" } else { "1" })?);
            }
        }
        if self.code.is_some() && negative && matches!(self.ty, I(_) | F(_)) {
            return Ok(Self::runtime(
                self.ty,
                format!("calc<{}>('-',0,{})", self.ty.native(), self.emit()),
            ));
        }
        self.data = match self.data {
            Signed(n) if negative => Signed(n.checked_neg().ok_or(OVER)?),
            Real(n) if negative => Real(-n),
            Signed(_) | Unsigned(_) | Real(_) if !negative => return Ok(self),
            _ => return Err("Ожидается число подходящего знака".into()),
        };
        let mut v = Self::checked(self.ty, self.data)?;
        v.constant = self.constant;
        Ok(v)
    }
    pub fn binary(&self, op: &str, r: &Self) -> Res {
        if crate::math::name(self.ty).is_some() || crate::math::name(r.ty).is_some() {
            return crate::math::binary(self, op, r);
        }
        let constant = self.constant && r.constant;
        if let (Text(a), Text(b), Str, Str, "+") = (&self.data, &r.data, self.ty, r.ty, op) {
            if self.code.is_some() || r.code.is_some() {
                return Ok(Self::runtime(
                    Str,
                    format!("Operands<str>{{{},{}}}.apply('+')", self.emit(), r.emit()),
                ));
            }
            if a.len() + b.len() > 4_000_000 {
                return Err("Слишком длинная строка".into());
            }
            return Ok(Self {
                ty: Str,
                data: Text(format!("{a}{b}")),
                percent: false,
                constant,
                code: None,
            });
        }
        let ty = match (self.ty, r.ty) {
            (F(a), F(b)) => F(a.max(b)),
            (F(n), _) | (_, F(n)) => F(n),
            (I(_) | U(_), I(_) | U(_)) if op == "/" => F(64),
            (_, b) if self.constant && !r.constant && self.cast(b).is_ok() => b,
            (a, _) if !self.constant && r.constant && r.cast(a).is_ok() => a,
            (I(a), I(b)) => I(a.max(b)),
            (U(a), U(b)) => U(a.max(b)),
            (I(a), U(b)) | (U(b), I(a)) if a > b => I(a),
            (_, b) if self.cast(b).is_ok() => b,
            (a, _) if r.cast(a).is_ok() => a,
            _ => return Err("Несовместимые типы операндов".into()),
        };
        // Integer '/' returns f64. Check representability separately from assignment conversions.
        let convert = |x: &Self| {
            let mut v = x.clone();
            if (op == "/" || (op == "*" && (self.percent || r.percent)))
                && matches!(x.ty, I(_) | U(_))
            {
                if let (Some(code), F(_)) = (&x.code, ty) {
                    return Ok(Self::runtime(ty, format!("exact<{}>({code})", ty.native())));
                }
                v.constant = true
            }
            v.cast(ty)
        };
        let (a, b) = (convert(self)?, convert(r)?);
        if self.code.is_some() || r.code.is_some() {
            if !matches!(ty, I(_) | U(_) | F(_)) {
                return Err("Ожидаются числа".into());
            }
            if op == "div" && matches!(ty, F(_)) {
                return Err("div требует целых чисел".into());
            }
            // A square has a fixed safe interval. Only coalesce identical
            // variable loads, never two evaluations of a general expression.
            if op == "*" && ty == I(64) {
                if let (Some(x), Some(y)) = (&a.code, &b.code) {
                    if x == y && x.starts_with('v') && x[1..].bytes().all(|b| b.is_ascii_digit()) {
                        return Ok(Self::runtime(ty, format!("square({x})")));
                    }
                }
            }
            let symbol = match op {
                "div" => "d",
                "**" => "^",
                s => s,
            };
            return Ok(Self::runtime(
                ty,
                format!(
                    "Operands<{}>{{{},{}}}.apply('{symbol}')",
                    ty.native(),
                    a.emit(),
                    b.emit()
                ),
            ));
        }
        let zero = "Деление на ноль";
        macro_rules! int_op{($x:expr,$y:expr)=>{match op{
 "+"=>$x.checked_add($y),"-"=>$x.checked_sub($y),"*"=>$x.checked_mul($y),
 "**"=>$x.checked_pow(u32::try_from($y).map_err(|_|"Степень должна быть неотрицательной и помещаться в u32")?),
 "div"|"%" if $y==0=>return Err(zero.into()),
 "div"=>$x.checked_div($y),"%"=>$x.checked_rem($y),
 _=>return Err("Неизвестная операция".into())}.ok_or(OVER)?}}
        let data = match (a.data, b.data) {
            (Signed(x), Signed(y)) => {
                let mut n = int_op!(x, y);
                if matches!(op, "div" | "%") && (x < 0) != (y < 0) && x % y != 0 {
                    n = if op == "div" { n - 1 } else { n + y }
                }
                Signed(n)
            }
            (Unsigned(x), Unsigned(y)) => Unsigned(int_op!(x, y)),
            (Real(x), Real(y)) => Real(match op {
                "+" => x + y,
                "-" => x - y,
                "*" => x * y,
                "/" => x / y,
                "**" => x.powf(y),
                "%" => {
                    let rem = x % y;
                    if rem != 0.0 && rem.is_sign_negative() != y.is_sign_negative() {
                        rem + y
                    } else {
                        rem
                    }
                }
                _ => return Err("div требует целых чисел".into()),
            }),
            _ => return Err(format!("Оператор {op} недоступен для {}", ty.label())),
        };
        let mut val = Self::checked(ty, data)?;
        val.constant = constant;
        Ok(val)
    }
}
