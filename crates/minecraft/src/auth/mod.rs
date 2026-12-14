mod error;
mod flow;
mod model;

use chrono::{DateTime, Duration, Utc};
use common::pagination::{Page, Paginated};
use tokio::sync::Mutex;
use uuid::Uuid;

pub use error::{AuthError, AuthErrorCode, Step};
pub(crate) use flow::msa::CLIENT_ID;
pub use flow::msa::REDIRECT_URL;
pub use model::{Account, LoginSession};

use db::minecraft::{MinecraftAccount, XboxDevice};
use db::{Database, Repository};
use flow::http::Dated;
use flow::signing::DeviceKey;
use flow::{minecraft, msa, xbox};
use model::needs_refresh;

pub struct Auth {
    http: common::http::Client,
    db: Database,
    device_lock: Mutex<()>,
    refresh_lock: Mutex<()>,
}

struct Device {
    key: DeviceKey,
    token: String,
}

struct Session {
    access_token: String,
    refresh_token: String,
    expires_at: DateTime<Utc>,
}

impl Auth {
    pub fn new(db: Database, http: common::http::Client) -> Self {
        Self {
            http,
            db,
            device_lock: Mutex::new(()),
            refresh_lock: Mutex::new(()),
        }
    }

    #[tracing::instrument(skip_all)]
    pub async fn begin_login(&self) -> Result<LoginSession, AuthError> {
        let (device, date) = self.device(Utc::now()).await?;
        let pkce = msa::Pkce::generate();
        let sisu = xbox::sisu_authenticate(
            &self.http,
            &device.key,
            &device.token,
            &pkce.challenge,
            date,
        )
        .await?;

        Ok(LoginSession {
            url: sisu.redirect_url,
            verifier: pkce.verifier,
            session_id: sisu.session_id,
        })
    }

    #[tracing::instrument(skip_all)]
    pub async fn finish_login(
        &self,
        session: LoginSession,
        code: &str,
    ) -> Result<Account, AuthError> {
        let msa = msa::exchange_code(&self.http, code, &session.verifier).await?;
        let session_tokens = self.authorize(msa, Some(&session.session_id)).await?;

        minecraft::entitlements(&self.http, &session_tokens.access_token).await?;
        let profile = minecraft::profile(&self.http, &session_tokens.access_token).await?;

        let account = MinecraftAccount {
            id: profile.id,
            name: profile.name,
            access_token: session_tokens.access_token,
            refresh_token: session_tokens.refresh_token,
            expires_at: session_tokens.expires_at,
            active: false,
        };
        let accounts = self.db.minecraft_accounts();
        accounts.upsert(&account).await?;
        accounts.set_active(account.id).await?;
        tracing::info!(id = %account.id, name = %account.name, "account signed in");
        Ok(Account {
            active: true,
            ..account.into()
        })
    }

    pub async fn accounts(&self, page: Page) -> Result<Paginated<Account>, AuthError> {
        Ok(self
            .db
            .minecraft_accounts()
            .list(page)
            .await?
            .map(Account::from))
    }

    pub async fn active_account(&self) -> Result<Option<Account>, AuthError> {
        Ok(self
            .db
            .minecraft_accounts()
            .active()
            .await?
            .map(Account::from))
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_active(&self, id: Uuid) -> Result<(), AuthError> {
        if self.db.minecraft_accounts().set_active(id).await? {
            Ok(())
        } else {
            Err(AuthError::AccountNotFound(id))
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove(&self, id: Uuid) -> Result<(), AuthError> {
        if self.db.minecraft_accounts().remove(id).await? {
            Ok(())
        } else {
            Err(AuthError::AccountNotFound(id))
        }
    }

    pub async fn account(&self, id: Uuid) -> Result<Account, AuthError> {
        self.record(id).await.map(Account::from)
    }

    pub async fn stored_token(&self, id: Uuid) -> Result<String, AuthError> {
        Ok(self.record(id).await?.access_token)
    }

    #[tracing::instrument(level = "debug", skip(self))]
    pub async fn access_token(&self, id: Uuid) -> Result<String, AuthError> {
        let account = self.record(id).await?;
        if !needs_refresh(account.expires_at) {
            return Ok(account.access_token);
        }

        let _guard = self.refresh_lock.lock().await;
        let account = self.record(id).await?;
        if !needs_refresh(account.expires_at) {
            return Ok(account.access_token);
        }

        tracing::info!("refreshing access token");
        let msa = msa::refresh(&self.http, &account.refresh_token).await?;
        let session = self.authorize(msa, None).await?;

        self.db
            .minecraft_accounts()
            .update_tokens(
                id,
                &session.access_token,
                &session.refresh_token,
                session.expires_at,
            )
            .await?;
        tracing::info!(expires_at = %session.expires_at, "access token refreshed");
        Ok(session.access_token)
    }

    async fn record(&self, id: Uuid) -> Result<MinecraftAccount, AuthError> {
        self.db
            .minecraft_accounts()
            .get(&id)
            .await?
            .ok_or(AuthError::AccountNotFound(id))
    }

    #[tracing::instrument(level = "debug", skip_all)]
    async fn authorize(
        &self,
        msa: Dated<msa::MsaTokens>,
        session_id: Option<&str>,
    ) -> Result<Session, AuthError> {
        let (device, date) = self.device(msa.date).await?;
        let sisu = xbox::sisu_authorize(
            &self.http,
            &device.key,
            &device.token,
            &msa.value.access_token,
            session_id,
            date,
        )
        .await?;
        let xsts = xbox::xsts_authorize(
            &self.http,
            &device.key,
            &device.token,
            &sisu.value,
            sisu.date,
        )
        .await?;
        let token = minecraft::login(&self.http, &xsts).await?;

        Ok(Session {
            expires_at: Utc::now() + Duration::seconds(token.expires_in),
            access_token: token.access_token,
            refresh_token: msa.value.refresh_token,
        })
    }

    async fn device(&self, date: DateTime<Utc>) -> Result<(Device, DateTime<Utc>), AuthError> {
        let _guard = self.device_lock.lock().await;

        let stored = self.db.xbox_devices().current().await?;
        let key = stored
            .as_ref()
            .and_then(|d| DeviceKey::from_pem(d.key_id, &d.private_key).ok());

        let key = match (stored, key) {
            (Some(stored), Some(key)) if stored.not_after > date => {
                return Ok((
                    Device {
                        key,
                        token: stored.token,
                    },
                    date,
                ));
            }
            (_, Some(key)) => key,
            (_, None) => {
                tracing::info!("generating new xbox device key");
                DeviceKey::generate()?
            }
        };

        tracing::info!("requesting xbox device token");

        let token = xbox::device_token(&self.http, &key, date).await?;
        self.db
            .xbox_devices()
            .replace(&XboxDevice {
                key_id: key.id,
                private_key: key.to_pem()?,
                token: token.value.token.clone(),
                not_after: token.value.not_after,
            })
            .await?;

        Ok((
            Device {
                key,
                token: token.value.token,
            },
            token.date,
        ))
    }
}
