use std::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{Envelope, expand};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        })
    }
}

pub trait Route: Serialize + DeserializeOwned {
    const METHOD: Method;
    const PATH: &'static str;
    type Body: Serialize + DeserializeOwned;
    type Response: Envelope;

    fn path(&self) -> String {
        expand(Self::PATH, self)
    }
}
