use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{Envelope, expand};

pub trait Upload: Serialize + DeserializeOwned {
    const PATH: &'static str;
    type Response: Envelope;

    fn path(&self) -> String {
        expand(Self::PATH, self)
    }
}
