use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A WIT type as the wire sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Type {
    Bool,
    U8,
    U16,
    U32,
    U64,
    S8,
    S16,
    S32,
    S64,
    F32,
    F64,
    Char,
    String,
    List(Box<Type>),
    Option(Box<Type>),
    Tuple(Vec<Type>),
    Result {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ok: Option<Box<Type>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        err: Option<Box<Type>>,
    },
    Named(String),
}

/// A record field or a function parameter, named as in the WIT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: Type,
}

/// A variant case; `ty` is its payload, absent for a unit case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub ty: Option<Type>,
}

/// What a named type is made of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Def {
    Record(Vec<Field>),
    Variant(Vec<Case>),
    Enum(Vec<String>),
}

/// A function a module may call. `result` is a success's value; a failure is the
/// `plugin-error`, never part of the value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Function {
    pub interface: String,
    pub name: String,
    pub params: Vec<Field>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Type>,
    pub long: bool,
    /// Seconds a call may take: the contracts it calls, or the longest wait for a `long` one.
    pub timeout: u64,
}

/// An exported `on-*` interface: the event a subscription delivers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topic {
    pub interface: String,
    pub event: Type,
}

/// The named types (keyed `<interface>.<name>`), callable functions and topics read from the WIT.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub types: BTreeMap<String, Def>,
    pub functions: Vec<Function>,
    pub topics: Vec<Topic>,
    /// The version of each package the table lists, as its WIT states it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub versions: BTreeMap<String, String>,
}

impl Table {
    /// The topic `interface` (`hestia:pkg/on-event`), if the table lists it.
    pub fn topic(&self, interface: &str) -> Option<&Topic> {
        self.topics
            .iter()
            .find(|topic| topic.interface == interface)
    }

    /// The function `name` of `interface` (`hestia:pkg/iface`), if the table lists it.
    pub fn function(&self, interface: &str, name: &str) -> Option<&Function> {
        self.functions
            .iter()
            .find(|function| function.interface == interface && function.name == name)
    }
}
