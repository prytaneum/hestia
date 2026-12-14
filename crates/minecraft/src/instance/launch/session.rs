use std::fmt;

use uuid::Uuid;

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

pub struct Session {
    credentials: Credentials,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("credentials", &self.credentials)
            .finish()
    }
}

impl Session {
    pub fn new(credentials: Credentials) -> Self {
        Self { credentials }
    }

    pub fn render(&self, argument: &str) -> String {
        argument
            .replace(SESSION, &self.session_id())
            .replace(ACCESS_TOKEN, &self.credentials.access_token)
    }

    pub fn secrets(&self) -> Vec<String> {
        vec![self.session_id(), self.credentials.access_token.clone()]
    }

    fn session_id(&self) -> String {
        format!(
            "token:{}:{}",
            self.credentials.access_token,
            self.credentials.uuid.simple()
        )
    }
}
