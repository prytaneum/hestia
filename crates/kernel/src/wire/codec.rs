use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{Map, Number, Value};

use super::table::{Def, Function, Table, Type};

/// Names the path and the expectation, never the value: a value can be user data or a secret.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub struct WireError {
    path: Vec<String>,
    reason: &'static str,
}

impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path.join("."), self.reason)
    }
}

fn bad<T>(reason: &'static str) -> Result<T, WireError> {
    Err(WireError {
        path: Vec::new(),
        reason,
    })
}

trait At<T> {
    fn at(self, segment: impl Into<String>) -> Result<T, WireError>;
}

impl<T> At<T> for Result<T, WireError> {
    fn at(self, segment: impl Into<String>) -> Result<T, WireError> {
        self.map_err(|mut error| {
            error.path.insert(0, segment.into());
            error
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    In,
    Out,
}

impl Table {
    /// The arguments a call carries, positional, each in serde's shape of the bindings.
    pub fn args_from_wire(
        &self,
        function: &Function,
        args: &Value,
    ) -> Result<Vec<Value>, WireError> {
        let Some(args) = args.as_array().filter(|a| a.len() == function.params.len()) else {
            return bad("expected one argument per parameter");
        };
        function
            .params
            .iter()
            .zip(args)
            .map(|(param, arg)| self.from_wire(&param.ty, arg).at(&param.name))
            .collect()
    }

    /// A call's success value as wire JSON; `null` for a function with no result.
    pub fn result_to_wire(&self, function: &Function, value: &Value) -> Result<Value, WireError> {
        match &function.result {
            Some(ty) => self.to_wire(ty, value),
            None => Ok(Value::Null),
        }
    }

    /// Wire JSON of `ty` as serde's shape of the generated bindings.
    pub fn from_wire(&self, ty: &Type, value: &Value) -> Result<Value, WireError> {
        self.walk(ty, value, Direction::In)
    }

    /// A value of `ty` in serde's shape of the generated bindings as wire JSON.
    pub fn to_wire(&self, ty: &Type, value: &Value) -> Result<Value, WireError> {
        self.walk(ty, value, Direction::Out)
    }

    fn walk(&self, ty: &Type, value: &Value, dir: Direction) -> Result<Value, WireError> {
        match ty {
            Type::Bool if value.is_boolean() => Ok(value.clone()),
            Type::Bool => bad("expected a boolean"),
            Type::U8 => integer(value, 0, u8::MAX.into()),
            Type::U16 => integer(value, 0, u16::MAX.into()),
            Type::U32 => integer(value, 0, u32::MAX.into()),
            Type::S8 => integer(value, i8::MIN.into(), i8::MAX.into()),
            Type::S16 => integer(value, i16::MIN.into(), i16::MAX.into()),
            Type::S32 => integer(value, i32::MIN.into(), i32::MAX.into()),
            Type::U64 => wide::<u64>(value, dir),
            Type::S64 => wide::<i64>(value, dir),
            Type::F32 | Type::F64 => match value.as_f64() {
                Some(number) if number.is_finite() => Ok(value.clone()),
                _ => bad("expected a finite number"),
            },
            Type::Char => match value.as_str() {
                Some(text) if text.chars().count() == 1 => Ok(value.clone()),
                _ => bad("expected one character"),
            },
            Type::String if value.is_string() => Ok(value.clone()),
            Type::String => bad("expected a string"),
            Type::List(item) if **item == Type::U8 => bytes(value, dir),
            Type::List(item) => {
                let Some(items) = value.as_array() else {
                    return bad("expected a list");
                };
                items
                    .iter()
                    .enumerate()
                    .map(|(i, item_value)| self.walk(item, item_value, dir).at(i.to_string()))
                    .collect::<Result<_, _>>()
                    .map(Value::Array)
            }
            Type::Option(_) if value.is_null() => Ok(Value::Null),
            Type::Option(inner) => self.walk(inner, value, dir),
            Type::Tuple(items) => {
                let Some(values) = value.as_array().filter(|v| v.len() == items.len()) else {
                    return bad("expected a tuple of the declared length");
                };
                items
                    .iter()
                    .zip(values)
                    .enumerate()
                    .map(|(i, (item, item_value))| {
                        self.walk(item, item_value, dir).at(i.to_string())
                    })
                    .collect::<Result<_, _>>()
                    .map(Value::Array)
            }
            Type::Result { ok, err } => self.result(ok.as_deref(), err.as_deref(), value, dir),
            Type::Named(id) => match self.types.get(id) {
                Some(Def::Record(fields)) => self.record(fields, value, dir),
                Some(Def::Variant(cases)) => self.variant(cases, value, dir),
                Some(Def::Enum(names)) => enumeration(names, value, dir),
                None => bad("a type the table does not define"),
            },
        }
    }

    fn record(
        &self,
        fields: &[super::table::Field],
        value: &Value,
        dir: Direction,
    ) -> Result<Value, WireError> {
        let Some(object) = value.as_object().filter(|o| o.len() == fields.len()) else {
            return bad("expected an object with exactly the record's fields");
        };
        let mut out = Map::new();
        for field in fields {
            let (from, to) = match dir {
                Direction::In => (camel(&field.name), snake(&field.name)),
                Direction::Out => (snake(&field.name), camel(&field.name)),
            };
            let Some(inner) = object.get(&from) else {
                return bad("a field is missing").at(from);
            };
            out.insert(to, self.walk(&field.ty, inner, dir).at(from)?);
        }
        Ok(Value::Object(out))
    }

    fn variant(
        &self,
        cases: &[super::table::Case],
        value: &Value,
        dir: Direction,
    ) -> Result<Value, WireError> {
        let (name, payload) = match dir {
            Direction::In => {
                let Some(object) = value
                    .as_object()
                    .filter(|o| o.keys().all(|k| k == "tag" || k == "val"))
                else {
                    return bad("expected { tag, val? }");
                };
                let Some(tag) = object.get("tag").and_then(Value::as_str) else {
                    return bad("expected a tag");
                };
                (tag.to_owned(), object.get("val"))
            }
            Direction::Out => match value {
                Value::String(case) => (case.clone(), None),
                Value::Object(object) if object.len() == 1 => {
                    let (case, payload) = object.iter().next().expect("one entry");
                    (case.clone(), Some(payload))
                }
                _ => return bad("expected a variant"),
            },
        };
        let Some(case) = cases.iter().find(|case| match dir {
            Direction::In => case.name == name,
            Direction::Out => pascal(&case.name) == name,
        }) else {
            return bad("an unknown case");
        };
        let tag = match dir {
            Direction::In => pascal(&case.name),
            Direction::Out => case.name.clone(),
        };
        match (&case.ty, payload, dir) {
            (None, None, Direction::In) => Ok(Value::String(tag)),
            (None, None, Direction::Out) => Ok(tagged(tag, None)),
            (Some(ty), Some(payload), Direction::In) => {
                let inner = self.walk(ty, payload, dir).at("val")?;
                Ok(Value::Object(Map::from_iter([(tag, inner)])))
            }
            (Some(ty), Some(payload), Direction::Out) => {
                let inner = self.walk(ty, payload, dir).at("val")?;
                Ok(tagged(tag, Some(inner)))
            }
            _ => bad("a case carries a value exactly when its type has one"),
        }
    }

    fn result(
        &self,
        ok: Option<&Type>,
        err: Option<&Type>,
        value: &Value,
        dir: Direction,
    ) -> Result<Value, WireError> {
        let (is_ok, payload) = match dir {
            Direction::In => {
                let Some(object) = value
                    .as_object()
                    .filter(|o| o.keys().all(|k| k == "tag" || k == "val"))
                else {
                    return bad("expected { tag, val? }");
                };
                match object.get("tag").and_then(Value::as_str) {
                    Some("ok") => (true, object.get("val")),
                    Some("err") => (false, object.get("val")),
                    _ => return bad("expected the tag ok or err"),
                }
            }
            Direction::Out => match value.as_object().filter(|o| o.len() == 1) {
                Some(object) if object.contains_key("Ok") => (true, object.get("Ok")),
                Some(object) if object.contains_key("Err") => (false, object.get("Err")),
                _ => return bad("expected Ok or Err"),
            },
        };
        let ty = if is_ok { ok } else { err };
        let side = if is_ok { "ok" } else { "err" };
        let inner = match (ty, payload, dir) {
            (Some(ty), Some(payload), _) => Some(self.walk(ty, payload, dir).at("val")?),
            (None, None, _) => None,
            (None, Some(Value::Null), Direction::Out) => None,
            _ => return bad("a result side carries a value exactly when its type has one"),
        };
        Ok(match dir {
            Direction::In => Value::Object(Map::from_iter([(
                if is_ok { "Ok" } else { "Err" }.to_owned(),
                inner.unwrap_or(Value::Null),
            )])),
            Direction::Out => tagged(side.to_owned(), inner),
        })
    }
}

fn tagged(tag: String, val: Option<Value>) -> Value {
    let mut object = Map::from_iter([("tag".to_owned(), Value::String(tag))]);
    if let Some(val) = val {
        object.insert("val".to_owned(), val);
    }
    Value::Object(object)
}

fn enumeration(names: &[String], value: &Value, dir: Direction) -> Result<Value, WireError> {
    let Some(text) = value.as_str() else {
        return bad("expected a string");
    };
    let found = names.iter().find_map(|name| match dir {
        Direction::In => (name == text).then(|| pascal(name)),
        Direction::Out => (pascal(name) == text).then(|| name.clone()),
    });
    match found {
        Some(case) => Ok(Value::String(case)),
        None => bad("an unknown enum case"),
    }
}

fn integer(value: &Value, low: i64, high: i64) -> Result<Value, WireError> {
    match value.as_i64() {
        Some(number) if (low..=high).contains(&number) => Ok(value.clone()),
        _ => bad("expected an integer in range"),
    }
}

/// 64-bit integers cross as canonical decimal strings: a JSON number is a double in
/// JavaScript and loses everything above 2^53.
fn wide<T>(value: &Value, dir: Direction) -> Result<Value, WireError>
where
    T: std::str::FromStr + std::fmt::Display,
    Number: From<T>,
{
    match (dir, value) {
        (Direction::In, Value::String(text)) => match text.parse::<T>() {
            Ok(number) if number.to_string() == *text => Ok(Value::Number(number.into())),
            _ => bad("expected a canonical decimal string in range"),
        },
        (Direction::Out, Value::Number(number)) => Ok(Value::String(number.to_string())),
        _ => bad("expected a 64-bit integer"),
    }
}

fn bytes(value: &Value, dir: Direction) -> Result<Value, WireError> {
    match (dir, value) {
        (Direction::In, Value::String(text)) => match STANDARD.decode(text) {
            Ok(raw) => Ok(Value::Array(raw.into_iter().map(Value::from).collect())),
            Err(_) => bad("expected padded standard base64"),
        },
        (Direction::Out, Value::Array(items)) => {
            let raw = items
                .iter()
                .map(|item| item.as_u64().and_then(|n| u8::try_from(n).ok()))
                .collect::<Option<Vec<u8>>>();
            match raw {
                Some(raw) => Ok(Value::String(STANDARD.encode(raw))),
                None => bad("expected a list of bytes"),
            }
        }
        _ => bad("expected bytes"),
    }
}

fn snake(name: &str) -> String {
    name.replace('-', "_")
}

fn pascal(name: &str) -> String {
    name.split('-').map(capitalise).collect()
}

fn camel(name: &str) -> String {
    let mut parts = name.split('-');
    let first = parts.next().unwrap_or_default().to_owned();
    first + &parts.map(capitalise).collect::<String>()
}

fn capitalise(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
