use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::PathBuf;

use chrono::Utc;
use common::pagination::{Page, Paginated};
use common::text::label;
use db::daemon::ServerRecord;
use db::{DaemonDatabase, DbError, Repository};
use tokio::sync::Mutex;
use uuid::Uuid;

use super::{NewServer, Property, Server, ServerError, ServerUpdate};
use crate::core::fs;
use crate::core::properties::Properties;

const SOFTWARE: &[&str] = &["vanilla"];
const MAX_LABEL_CHARS: usize = 64;
const MAX_KEY_CHARS: usize = 256;
const PROPERTIES_FILE: &str = "server.properties";

pub struct ServerManager {
    db: DaemonDatabase,
    root: PathBuf,
    properties: Mutex<()>,
}

impl ServerManager {
    pub fn new(db: DaemonDatabase, root: PathBuf) -> Self {
        Self {
            db,
            root,
            properties: Mutex::new(()),
        }
    }

    pub async fn list(&self, page: Page) -> Result<Paginated<Server>, ServerError> {
        Ok(self.db.servers().list(page).await?.map(Server::from))
    }

    pub async fn get(&self, server: &str) -> Result<Server, ServerError> {
        Ok(self.find(server).await?.into())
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
        let dir = self.dir(record.id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(ServerError::io(&dir))?;
        if let Err(error) = self.db.servers().insert(&record).await {
            let _ = tokio::fs::remove_dir(&dir).await;
            return Err(name_conflict(error, record.name));
        }
        tracing::info!(id = %record.id, "server created");
        Ok(record.into())
    }

    #[tracing::instrument(skip(self, update))]
    pub async fn update(&self, server: &str, update: ServerUpdate) -> Result<Server, ServerError> {
        let mut record = self.find(server).await?;
        if let Some(name) = update.name {
            record.name = label(&name, MAX_LABEL_CHARS).ok_or(ServerError::InvalidName)?;
        }
        if let Some(game_version) = update.game_version {
            record.game_version =
                label(&game_version, MAX_LABEL_CHARS).ok_or(ServerError::InvalidGameVersion)?;
        }
        if let Err(error) = self.db.servers().update(&record).await {
            return Err(name_conflict(error, record.name));
        }
        tracing::info!(id = %record.id, "server updated");
        Ok(record.into())
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove(&self, server: &str) -> Result<(), ServerError> {
        let record = self.find(server).await?;
        let dir = self.dir(record.id);
        let trash = self.root.join(format!("{}.removed", record.id));
        let staged = match fs::rename(&dir, &trash).await {
            Ok(()) => true,
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            Err(error) => return Err(ServerError::io(&dir)(error)),
        };
        if let Err(error) = self.db.servers().delete(&record.id).await {
            if staged && let Err(restore) = fs::rename(&trash, &dir).await {
                tracing::error!(%restore, "failed to restore the server directory");
            }
            return Err(error.into());
        }
        if staged {
            fs::discard(&trash).await;
        }
        tracing::info!(id = %record.id, "server removed");
        Ok(())
    }

    pub async fn properties(&self, server: &str) -> Result<Vec<Property>, ServerError> {
        let record = self.find(server).await?;
        Ok(entries(&self.read_properties(record.id).await?))
    }

    #[tracing::instrument(skip(self, changes))]
    pub async fn set_properties(
        &self,
        server: &str,
        changes: BTreeMap<String, Option<String>>,
    ) -> Result<Vec<Property>, ServerError> {
        let record = self.find(server).await?;
        if changes
            .keys()
            .any(|key| label(key, MAX_KEY_CHARS).as_deref() != Some(key.as_str()))
        {
            return Err(ServerError::InvalidProperty);
        }
        let _guard = self.properties.lock().await;
        let mut properties = self.read_properties(record.id).await?;
        for (key, value) in &changes {
            match value {
                Some(value) => properties.set(key, value),
                None => properties.remove(key),
            }
        }
        let path = self.dir(record.id).join(PROPERTIES_FILE);
        fs::write_atomic(&path, &properties.encode())
            .await
            .map_err(ServerError::io(&path))?;
        tracing::info!(id = %record.id, changed = changes.len(), "server properties updated");
        Ok(entries(&properties))
    }

    fn dir(&self, id: Uuid) -> PathBuf {
        self.root.join(id.to_string())
    }

    async fn find(&self, server: &str) -> Result<ServerRecord, ServerError> {
        if let Ok(id) = server.parse::<Uuid>()
            && let Some(record) = self.db.servers().get(&id).await?
        {
            return Ok(record);
        }
        self.db
            .servers()
            .by_name(server.trim())
            .await?
            .ok_or_else(|| ServerError::UnknownServer(server.to_owned()))
    }

    async fn read_properties(&self, id: Uuid) -> Result<Properties, ServerError> {
        let path = self.dir(id).join(PROPERTIES_FILE);
        match tokio::fs::read(&path).await {
            Ok(bytes) => Ok(Properties::decode(&bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Properties::decode(&[])),
            Err(error) => Err(ServerError::io(&path)(error)),
        }
    }
}

fn entries(properties: &Properties) -> Vec<Property> {
    properties
        .entries()
        .map(|(key, value)| Property { key, value })
        .collect()
}

fn name_conflict(error: DbError, name: String) -> ServerError {
    if error.is_unique_violation() {
        ServerError::NameTaken(name)
    } else {
        error.into()
    }
}
