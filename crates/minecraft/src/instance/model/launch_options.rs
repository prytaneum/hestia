use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LaunchOptions {
    pub account: Option<Uuid>,
}
