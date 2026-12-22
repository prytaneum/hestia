use std::path::PathBuf;

use chrono::Utc;
use db::DaemonDatabase;
use db::daemon::ServerRecord;
use uuid::Uuid;

use super::label::label;
use super::{NewServer, Server, ServerError};

const SOFTWARE: &[&str] = &["vanilla"];

pub struct ServerManager {
    db: DaemonDatabase,
    root: PathBuf,
}

impl ServerManager {
    pub fn new(db: DaemonDatabase, root: PathBuf) -> Self {
        Self { db, root }
    }

    #[tracing::instrument(skip_all, fields(name = %new.name, software = %new.software))]
    pub async fn create(&self, new: NewServer) -> Result<Server, ServerError> {
        let name = label(&new.name).ok_or(ServerError::InvalidName)?;
        if !SOFTWARE.contains(&new.software.as_str()) {
            return Err(ServerError::UnknownSoftware(new.software));
        }
        let game_version = label(&new.game_version).ok_or(ServerError::InvalidGameVersion)?;

        let record = ServerRecord {
            id: Uuid::new_v4(),
            name,
            software: new.software,
            game_version,
            created_at: Utc::now(),
        };
        let dir = self.root.join(record.id.to_string());
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(ServerError::io(&dir))?;
        match self.db.servers().create(&record).await {
            Ok(true) => {
                tracing::info!(id = %record.id, "server created");
                Ok(record.into())
            }
            Ok(false) => {
                let _ = tokio::fs::remove_dir(&dir).await;
                Err(ServerError::NameTaken(record.name))
            }
            Err(error) => {
                let _ = tokio::fs::remove_dir(&dir).await;
                Err(error.into())
            }
        }
    }
}
