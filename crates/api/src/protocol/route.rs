use std::fmt::Display;

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Serialize;
use serde::de::DeserializeOwned;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Delete,
}

pub trait Route {
    const METHOD: Method;
    const PATH: &'static str;
    type Body: Serialize + DeserializeOwned;
    type Response: Serialize + DeserializeOwned;

    fn path(&self) -> String {
        Self::PATH.to_owned()
    }
}

pub fn segment(value: &str) -> impl Display + '_ {
    utf8_percent_encode(value, NON_ALPHANUMERIC)
}
