use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use rand::RngExt;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::http::{self, Dated};
use crate::auth::error::{AuthError, Step};

pub const CLIENT_ID: &str = "00000000402b5328";
pub const REDIRECT_URL: &str = "https://login.live.com/oauth20_desktop.srf";
pub const SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";

const TOKEN_URL: &str = "https://login.live.com/oauth20_token.srf";

#[derive(Deserialize)]
pub struct MsaTokens {
    pub access_token: String,
    pub refresh_token: String,
}

pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
}

impl Pkce {
    pub fn generate() -> Self {
        let verifier = random_token();
        let challenge = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(&verifier));
        Self {
            verifier,
            challenge,
        }
    }
}

pub fn random_token() -> String {
    BASE64_URL_SAFE_NO_PAD.encode(rand::rng().random::<[u8; 32]>())
}

pub async fn exchange_code(
    client: &common::http::Client,
    code: &str,
    verifier: &str,
) -> Result<Dated<MsaTokens>, AuthError> {
    request(
        client,
        Step::OAuthToken,
        &[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("code_verifier", verifier),
        ],
    )
    .await
}

pub async fn refresh(
    client: &common::http::Client,
    refresh_token: &str,
) -> Result<Dated<MsaTokens>, AuthError> {
    request(
        client,
        Step::OAuthRefresh,
        &[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ],
    )
    .await
}

async fn request(
    client: &common::http::Client,
    step: Step,
    params: &[(&str, &str)],
) -> Result<Dated<MsaTokens>, AuthError> {
    let common = [
        ("client_id", CLIENT_ID),
        ("redirect_uri", REDIRECT_URL),
        ("scope", SCOPE),
    ];
    let form: Vec<_> = common.iter().chain(params).collect();

    let reply = http::send(
        step,
        client
            .post(TOKEN_URL)
            .header("Accept", "application/json")
            .form(&form),
    )
    .await?;

    Ok(Dated {
        date: reply.date,
        value: reply.body,
    })
}
