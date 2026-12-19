use std::fmt;

use uuid::Uuid;

use crate::process::Secrets;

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
