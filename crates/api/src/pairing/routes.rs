use serde::{Deserialize, Serialize};

use super::JoinToken;
use crate::protocol::{Data, Method, Route};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CreatePairing {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingToken {
    pub token: JoinToken,
    pub port: u16,
    pub expires_in_secs: u64,
}

impl Route for CreatePairing {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/pairing";
    type Body = ();
    type Response = Data<PairingToken>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Join {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinRequest {
    pub secret: String,
    pub name: String,
    pub csr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinResponse {
    pub certificate: String,
}

impl Route for Join {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/join";
    type Body = JoinRequest;
    type Response = Data<JoinResponse>;
}
