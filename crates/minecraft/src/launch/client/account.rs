use std::fmt;

use uuid::Uuid;

use crate::auth::Auth;
use crate::instance::InstanceError;
use crate::launch::Secrets;

pub(crate) const ACCESS_TOKEN: &str = "${auth_access_token}";
pub(crate) const SESSION: &str = "${auth_session}";

#[derive(Clone)]
pub struct Credentials {
    pub name: String,
    pub uuid: Uuid,
    pub access_token: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("name", &self.name)
            .field("uuid", &self.uuid)
            .field("access_token", &"<redacted>")
            .finish()
    }
}

impl Credentials {
    pub(crate) fn secrets(&self) -> Secrets {
        let mut secrets = Secrets::default();
        secrets.insert(
            SESSION,
            format!("token:{}:{}", self.access_token, self.uuid.simple()),
        );
        secrets.insert(ACCESS_TOKEN, self.access_token.clone());
        secrets
    }
}

pub(crate) struct ResolvedCredentials {
    pub credentials: Credentials,
    pub offline: bool,
}

pub(crate) async fn credentials(
    auth: &Auth,
    account: Option<Uuid>,
) -> Result<ResolvedCredentials, InstanceError> {
    let account = match account {
        Some(id) => auth.account(id).await?,
        None => auth
            .active_account()
            .await?
            .ok_or(InstanceError::NoAccount)?,
    };
    let (access_token, offline) = match auth.access_token(account.id).await {
        Ok(token) => (token, false),
        Err(error) if error.is_network() => {
            tracing::warn!(%error, "token refresh failed, launching with the stored token");
            (auth.stored_token(account.id).await?, true)
        }
        Err(error) => return Err(error.into()),
    };
    Ok(ResolvedCredentials {
        credentials: Credentials {
            name: account.name,
            uuid: account.id,
            access_token,
        },
        offline,
    })
}
