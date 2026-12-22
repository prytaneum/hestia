use chrono::{DateTime, Duration, Utc};
use db::minecraft::MinecraftAccount;
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

const REFRESH_MARGIN: Duration = Duration::minutes(5);

#[derive(Debug, Clone, Serialize, TS)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub active: bool,
}

impl From<MinecraftAccount> for Account {
    fn from(account: MinecraftAccount) -> Self {
        Self {
            id: account.id,
            name: account.name,
            active: account.active,
        }
    }
}

pub(crate) fn needs_refresh(expires_at: DateTime<Utc>) -> bool {
    expires_at <= Utc::now() + REFRESH_MARGIN
}

pub struct LoginSession {
    pub url: String,
    pub(crate) verifier: String,
    pub(crate) session_id: String,
}
