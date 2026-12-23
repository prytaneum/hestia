use serde::Serialize;
use serde::de::DeserializeOwned;

use super::expand;

pub trait Download: Serialize + DeserializeOwned {
    const PATH: &'static str;

    fn path(&self) -> String {
        expand(Self::PATH, self)
    }
}
