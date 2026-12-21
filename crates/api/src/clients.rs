use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::pairing::Fingerprint;
use crate::protocol::{Method, Route, segment};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairedClient {
    pub id: String,
    pub name: String,
    pub fingerprint: Fingerprint,
    pub paired_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ListClients;

impl Route for ListClients {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/clients";
    type Body = ();
    type Response = Vec<PairedClient>;
}

#[derive(Debug, Clone, Deserialize)]
pub struct RevokeClient {
    pub id: String,
}

impl Route for RevokeClient {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/clients/{id}";
    type Body = ();
    type Response = ();

    fn path(&self) -> String {
        format!("/v1/clients/{}", segment(&self.id))
    }
}
