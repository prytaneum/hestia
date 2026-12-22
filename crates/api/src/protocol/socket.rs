use serde::Serialize;
use serde::de::DeserializeOwned;

use super::expand;

pub trait Socket: Serialize + DeserializeOwned {
    const PATH: &'static str;
    type Request: Serialize + DeserializeOwned;
    type Event: Serialize + DeserializeOwned;

    fn path(&self) -> String {
        expand(Self::PATH, self)
    }
}
