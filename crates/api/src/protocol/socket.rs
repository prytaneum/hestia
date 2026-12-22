use serde::Serialize;
use serde::de::DeserializeOwned;

pub trait Socket {
    const PATH: &'static str;
    type Request: Serialize + DeserializeOwned;
    type Event: Serialize + DeserializeOwned;

    fn path(&self) -> String;
}
