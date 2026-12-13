use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::http::{self, Dated, Reply};
use super::msa::{self, CLIENT_ID, REDIRECT_URL, SCOPE};
use super::signing::DeviceKey;
use crate::auth::error::{AuthError, Step};

const MINECRAFT_TITLE_ID: &str = "1794566092";

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct XboxToken {
    pub token: String,
    pub not_after: DateTime<Utc>,
    #[serde(default)]
    pub display_claims: Value,
}

impl XboxToken {
    pub fn user_hash(&self) -> Option<&str> {
        self.display_claims["xui"][0]["uhs"].as_str()
    }
}

pub struct SisuSession {
    pub session_id: String,
    pub redirect_url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SisuTokens {
    pub user_token: XboxToken,
    pub title_token: XboxToken,
}

pub async fn device_token(
    client: &common::http::Client,
    key: &DeviceKey,
    date: DateTime<Utc>,
) -> Result<Dated<XboxToken>, AuthError> {
    let body = json!({
        "Properties": {
            "AuthMethod": "ProofOfPossession",
            "Id": format!("{{{}}}", key.id.to_string().to_uppercase()),
            "DeviceType": "Win32",
            "Version": "10.16.0",
            "ProofKey": key.proof_key(),
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT",
    });
    let reply = signed::<XboxToken>(
        client,
        Step::DeviceToken,
        "https://device.auth.xboxlive.com/device/authenticate",
        &body,
        key,
        date,
    )
    .await?;
    Ok(dated(reply))
}

pub async fn sisu_authenticate(
    client: &common::http::Client,
    key: &DeviceKey,
    device_token: &str,
    code_challenge: &str,
    date: DateTime<Utc>,
) -> Result<SisuSession, AuthError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Body {
        msa_oauth_redirect: String,
    }

    let body = json!({
        "AppId": CLIENT_ID,
        "DeviceToken": device_token,
        "Offers": [SCOPE],
        "Query": {
            "code_challenge": code_challenge,
            "code_challenge_method": "S256",
            "state": msa::random_token(),
            "prompt": "select_account",
        },
        "RedirectUri": REDIRECT_URL,
        "Sandbox": "RETAIL",
        "TokenType": "code",
        "TitleId": MINECRAFT_TITLE_ID,
    });
    let reply = signed::<Body>(
        client,
        Step::SisuAuthenticate,
        "https://sisu.xboxlive.com/authenticate",
        &body,
        key,
        date,
    )
    .await?;

    let session_id = reply
        .headers
        .get("X-SessionId")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| AuthError::Internal("SISU response has no session id".into()))?
        .to_owned();

    Ok(SisuSession {
        session_id,
        redirect_url: reply.body.msa_oauth_redirect,
    })
}

pub async fn sisu_authorize(
    client: &common::http::Client,
    key: &DeviceKey,
    device_token: &str,
    msa_access_token: &str,
    session_id: Option<&str>,
    date: DateTime<Utc>,
) -> Result<Dated<SisuTokens>, AuthError> {
    let body = json!({
        "AccessToken": format!("t={msa_access_token}"),
        "AppId": CLIENT_ID,
        "DeviceToken": device_token,
        "ProofKey": key.proof_key(),
        "Sandbox": "RETAIL",
        "SessionId": session_id,
        "SiteName": "user.auth.xboxlive.com",
        "RelyingParty": "http://xboxlive.com",
        "UseModernGamertag": true,
    });
    let reply = signed::<SisuTokens>(
        client,
        Step::SisuAuthorize,
        "https://sisu.xboxlive.com/authorize",
        &body,
        key,
        date,
    )
    .await?;
    Ok(dated(reply))
}

pub async fn xsts_authorize(
    client: &common::http::Client,
    key: &DeviceKey,
    device_token: &str,
    sisu: &SisuTokens,
    date: DateTime<Utc>,
) -> Result<XboxToken, AuthError> {
    let body = json!({
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT",
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [sisu.user_token.token],
            "DeviceToken": device_token,
            "TitleToken": sisu.title_token.token,
        },
    });
    let reply = signed::<XboxToken>(
        client,
        Step::XstsAuthorize,
        "https://xsts.auth.xboxlive.com/xsts/authorize",
        &body,
        key,
        date,
    )
    .await?;
    Ok(reply.body)
}

async fn signed<T: DeserializeOwned>(
    client: &common::http::Client,
    step: Step,
    url: &str,
    body: &Value,
    key: &DeviceKey,
    date: DateTime<Utc>,
) -> Result<Reply<T>, AuthError> {
    let url = reqwest::Url::parse(url).map_err(|e| AuthError::Internal(e.to_string()))?;
    let body = serde_json::to_vec(body).map_err(|e| AuthError::Internal(e.to_string()))?;
    let signature = key.sign(url.path(), &body, date);

    let mut request = client
        .post(url)
        .header("Content-Type", "application/json; charset=utf-8")
        .header("Accept", "application/json")
        .header("Signature", signature);

    if step != Step::SisuAuthorize {
        request = request.header("x-xbl-contract-version", "1");
    }

    http::send(step, request.body(body)).await
}

fn dated<T>(reply: Reply<T>) -> Dated<T> {
    Dated {
        date: reply.date,
        value: reply.body,
    }
}
