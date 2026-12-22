use common::pagination::Paginated;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::Data;

pub trait Envelope: Serialize + DeserializeOwned {
    type Payload;

    fn from_payload(payload: Self::Payload) -> Self;

    fn into_payload(self) -> Self::Payload;
}

impl Envelope for () {
    type Payload = ();

    fn from_payload((): ()) -> Self {}

    fn into_payload(self) {}
}

impl<T: Serialize + DeserializeOwned> Envelope for Data<T> {
    type Payload = T;

    fn from_payload(data: T) -> Self {
        Self { data }
    }

    fn into_payload(self) -> T {
        self.data
    }
}

impl<T: Serialize + DeserializeOwned> Envelope for Paginated<T> {
    type Payload = Self;

    fn from_payload(page: Self) -> Self {
        page
    }

    fn into_payload(self) -> Self {
        self
    }
}
