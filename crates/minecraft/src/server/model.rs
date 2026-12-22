use chrono::{DateTime, Utc};
use db::daemon::ServerRecord;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Server {
    pub id: Uuid,
    pub name: String,
    pub software: String,
    pub game_version: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewServer {
    pub name: String,
    pub software: String,
    pub game_version: String,
}

#[derive(Debug, Clone, Default)]
pub struct ServerUpdate {
    pub name: Option<String>,
    pub game_version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Property {
    pub key: String,
    pub value: String,
}

impl From<ServerRecord> for Server {
    fn from(record: ServerRecord) -> Self {
        Self {
            id: record.id,
            name: record.name,
            software: record.software,
            game_version: record.game_version,
            created_at: record.created_at,
        }
    }
}
