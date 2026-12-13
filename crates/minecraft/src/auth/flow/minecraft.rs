use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::http;
use super::xbox::XboxToken;
use crate::auth::error::{AuthError, Step};

const API: &str = "https://api.minecraftservices.com";

#[derive(Deserialize)]
pub struct MinecraftToken {
    pub access_token: String,
    pub expires_in: i64,
}

#[derive(Deserialize)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
}

pub async fn login(
    client: &common::http::Client,
    xsts: &XboxToken,
) -> Result<MinecraftToken, AuthError> {
    let user_hash = xsts
        .user_hash()
        .ok_or_else(|| AuthError::Internal("XSTS token has no user hash".into()))?;

    let request = client
        .post(format!("{API}/launcher/login"))
        .header("Accept", "application/json")
        .json(&json!({
            "platform": "PC_LAUNCHER",
            "xtoken": format!("XBL3.0 x={user_hash};{}", xsts.token),
        }));

    Ok(http::send(Step::MinecraftToken, request).await?.body)
}

pub async fn entitlements(client: &common::http::Client, token: &str) -> Result<(), AuthError> {
    let request = client
        .get(format!("{API}/entitlements/license"))
        .query(&[("requestId", Uuid::new_v4().to_string())])
        .header("Accept", "application/json")
        .bearer_auth(token);

    http::send::<serde_json::Value>(Step::Entitlements, request).await?;
    Ok(())
}

pub async fn profile(client: &common::http::Client, token: &str) -> Result<Profile, AuthError> {
    let request = client
        .get(format!("{API}/minecraft/profile"))
        .header("Accept", "application/json")
        .bearer_auth(token);

    Ok(http::send(Step::Profile, request).await?.body)
}
