use std::path::PathBuf;

use chrono::Utc;
use common::pagination::{Page, Paginated};
use db::daemon::ServerRecord;
use db::{DaemonDatabase, Repository};
use uuid::Uuid;

use super::{NewServer, Server, ServerError};
use common::text::label;

const SOFTWARE: &[&str] = &["vanilla"];
const MAX_LABEL_CHARS: usize = 64;

pub struct ServerManager {
    db: DaemonDatabase,
    root: PathBuf,
}

impl ServerManager {
    pub fn new(db: DaemonDatabase, root: PathBuf) -> Self {
        Self { db, root }
    }

    pub async fn list(&self, page: Page) -> Result<Paginated<Server>, ServerError> {
        Ok(self.db.servers().list(page).await?.map(Server::from))
    }

    #[tracing::instrument(skip_all, fields(name = %new.name, software = %new.software))]
    pub async fn create(&self, new: NewServer) -> Result<Server, ServerError> {
        let name = label(&new.name, MAX_LABEL_CHARS).ok_or(ServerError::InvalidName)?;
        if !SOFTWARE.contains(&new.software.as_str()) {
            return Err(ServerError::UnknownSoftware(new.software));
        }
        let game_version =
            label(&new.game_version, MAX_LABEL_CHARS).ok_or(ServerError::InvalidGameVersion)?;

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
        if let Err(error) = self.db.servers().insert(&record).await {
            let _ = tokio::fs::remove_dir(&dir).await;
            return Err(if error.is_unique_violation() {
                ServerError::NameTaken(record.name)
            } else {
                error.into()
            });
        }
        tracing::info!(id = %record.id, "server created");
        Ok(record.into())
    }
}
