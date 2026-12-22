use chrono::{DateTime, Utc};
use common::pagination::{Page, Paginated};
use serde::{Deserialize, Serialize};

use crate::pairing::Fingerprint;
use crate::protocol::{Method, Route};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedClient {
    pub id: String,
    pub name: String,
    pub fingerprint: Fingerprint,
    pub paired_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ListClients(pub Page);

impl Route for ListClients {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/clients";
    type Body = ();
    type Response = Paginated<PairedClient>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevokeClient {
    pub id: String,
}

impl Route for RevokeClient {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/clients/{id}";
    type Body = ();
    type Response = ();
}
