// Intern compound types once per compiler thread. The command-line compiler
// processes one module. Copies of Type remain small in bindings and overloads.
use super::Type;
use std::{cell::RefCell, collections::HashMap};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Maybe(Type),
    ResultOf(Type, Type),
    Null,
    Error,
    List(Type),
    Array(Type, usize),
    Dict(Type, Type),
    Set(Type),
    Tuple(Vec<Type>),
}

#[derive(Default)]
struct Types {
    ids: HashMap<Kind, usize>,
    entries: Vec<(Kind, String, String)>,
}
thread_local! { static TYPES:RefCell<Types> = RefCell::default(); }

impl Kind {
    pub fn intern(self) -> Result<Type, String> {
        if let Some(id) = TYPES.with(|t| t.borrow().ids.get(&self).copied()) {
            return Ok(Type::Group(id));
        }
        let (name, args, n) = match &self {
            Self::Maybe(t) => ("maybe", vec![*t], None),
            Self::ResultOf(t, e) => ("result", vec![*t, *e], None),
            Self::Null => ("null", vec![], None),
            Self::Error => ("error", vec![], None),
            Self::List(t) => ("list", vec![*t], None),
            Self::Array(t, n) => ("array", vec![*t], Some(*n)),
            Self::Set(t) => ("set", vec![*t], None),
            Self::Dict(k, v) => ("dict", vec![*k, *v], None),
            Self::Tuple(ts) => ("tuple", ts.clone(), None),
        };
        let mut labels = vec![];
        let mut native = vec![];
        let mut length = 0;
        for t in args {
            let ty = t.native();
            length += ty.len();
            if length > 4096 {
                return Err("Слишком сложный тип коллекции".into());
            }
            labels.push(match t {
                Type::I(64) => "int".into(),
                Type::U(64) => "uint".into(),
                Type::F(64) => "float".into(),
                _ => t.label(),
            });
            native.push(ty);
        }
        if let Some(n) = n {
            labels.push(n.to_string());
            native.push(n.to_string())
        }
        let label = format!("{name}[{}]", labels.join(", "));
        let code = format!("cel_{name}<{}>", native.join(","));
        let (label, code) = match self {
            Self::Maybe(_) => (format!("{}?", labels[0]), code),
            Self::ResultOf(..) => (format!("Result[{}]", labels.join(", ")), code),
            Self::Null | Self::Error => (name.into(), format!("cel_{name}")),
            _ => (label, code),
        };
        Ok(TYPES.with(|t| {
            let mut t = t.borrow_mut();
            let id = t.entries.len();
            t.ids.insert(self.clone(), id);
            t.entries.push((self, label, code));
            Type::Group(id)
        }))
    }
    pub fn item(&self) -> Option<Type> {
        match self {
            Self::List(t) | Self::Set(t) | Self::Array(t, _) | Self::Dict(t, _) => Some(*t),
            Self::Maybe(_) | Self::ResultOf(..) | Self::Null | Self::Error => None,
            Self::Tuple(ts) => ts.first().copied().filter(|x| ts.iter().all(|t| t == x)),
        }
    }
}
impl Type {
    pub fn group(self) -> Option<Kind> {
        self.kind().filter(|k| {
            !matches!(
                k,
                Kind::Maybe(_) | Kind::ResultOf(..) | Kind::Null | Kind::Error
            )
        })
    }
    pub fn optional(self) -> Option<Type> {
        if let Some(Kind::Maybe(t)) = self.kind() {
            Some(t)
        } else {
            None
        }
    }
    pub fn kind(self) -> Option<Kind> {
        if let Self::Group(id) = self {
            Some(TYPES.with(|t| t.borrow().entries[id].0.clone()))
        } else {
            None
        }
    }
    pub(super) fn compound_name(id: usize, native: bool) -> String {
        TYPES.with(|t| {
            let t = t.borrow();
            let e = &t.entries[id];
            if native {
                e.2.clone()
            } else {
                e.1.clone()
            }
        })
    }
}
