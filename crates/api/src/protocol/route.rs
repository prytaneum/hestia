use std::fmt::Display;

use common::pagination::Page;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::Envelope;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Patch,
    Delete,
}

pub trait Route {
    const METHOD: Method;
    const PATH: &'static str;
    type Body: Serialize + DeserializeOwned;
    type Response: Envelope;

    fn path(&self) -> String {
        Self::PATH.to_owned()
    }
}

pub fn segment(value: &str) -> impl Display + '_ {
    utf8_percent_encode(value, NON_ALPHANUMERIC)
}

pub fn paged(path: &str, page: Page) -> String {
    with_query(path, &page)
}

pub fn with_query(path: &str, query: &impl Serialize) -> String {
    let query = serde_urlencoded::to_string(query).expect("a query is always encodable");
    format!("{path}?{query}")
}
