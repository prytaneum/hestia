use uuid::Uuid;

use super::InstanceError;
use crate::auth::Auth;
use crate::launch::client::Credentials;

pub(super) struct ResolvedCredentials {
    pub credentials: Credentials,
    pub offline: bool,
}

pub(super) async fn credentials(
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
