use std::collections::{BTreeMap, HashMap};
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::Utc;
use common::pagination::{Page, Paginated};
use common::text::label;
use db::daemon::ServerRecord;
use db::{DaemonDatabase, DbError, Json, Repository};
use tokio::sync::Mutex as AsyncMutex;
use uuid::Uuid;

use super::session::{Requests, Session};
use super::{NewServer, Property, Server, ServerError, ServerToolkit, ServerUpdate};
use crate::core::fs;
use crate::core::properties::Properties;

const SOFTWARE: &[&str] = &["vanilla"];
const DEFAULT_MEMORY_MAX: u32 = 2048;
const MAX_LABEL_CHARS: usize = 64;
const MAX_KEY_CHARS: usize = 256;
const PROPERTIES_FILE: &str = "server.properties";
const EULA_FILE: &str = "eula.txt";
const EULA_ACCEPTED: &[u8] = b"eula=true\n";

pub struct ServerManager {
    pub(super) toolkit: ServerToolkit,
    pub(super) db: DaemonDatabase,
    root: PathBuf,
    pub(super) properties: AsyncMutex<()>,
    sessions: Mutex<Sessions>,
}

#[derive(Default)]
struct Sessions {
    closing: bool,
    by_id: HashMap<Uuid, Arc<Session>>,
}

impl ServerManager {
    pub fn new(db: DaemonDatabase, root: PathBuf, toolkit: ServerToolkit) -> Self {
        Self {
            toolkit,
            db,
            root,
            properties: AsyncMutex::new(()),
            sessions: Mutex::default(),
        }
    }

    pub async fn list(&self, page: Page) -> Result<Paginated<Server>, ServerError> {
        let records = self.db.servers().list(page).await?;
        Ok(records.map(|record| self.describe(record)))
    }

    pub async fn get(&self, server: &str) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip_all, fields(name = %new.name, software = %new.software))]
    pub async fn create(&self, new: NewServer) -> Result<Server, ServerError> {
        let name = label(&new.name, MAX_LABEL_CHARS).ok_or(ServerError::InvalidName)?;
        if !SOFTWARE.contains(&new.software.as_str()) {
            return Err(ServerError::UnknownSoftware(new.software));
        }
        let game_version =
            label(&new.game_version, MAX_LABEL_CHARS).ok_or(ServerError::InvalidGameVersion)?;
        if !new.eula {
            return Err(ServerError::EulaNotAccepted);
        }
        self.release(&game_version).await?;

        let record = ServerRecord {
            id: Uuid::new_v4(),
            name,
            software: new.software,
            game_version,
            memory_max: new.memory_max.unwrap_or(DEFAULT_MEMORY_MAX),
            jvm_args: Json(new.jvm_args),
            created_at: Utc::now(),
        };
        let dir = self.dir(record.id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(ServerError::io(&dir))?;
        let eula = dir.join(EULA_FILE);
        fs::write_atomic(&eula, EULA_ACCEPTED)
            .await
            .map_err(ServerError::io(&eula))?;
        if let Err(error) = self.db.servers().insert(&record).await {
            fs::discard(&dir).await;
            return Err(name_conflict(error, record.name));
        }
        tracing::info!(id = %record.id, "server created");
        Ok(self.describe(record))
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
            self.release(&record.game_version).await?;
        }
        if let Some(memory_max) = update.memory_max {
            record.memory_max = memory_max;
        }
        if let Some(jvm_args) = update.jvm_args {
            record.jvm_args = Json(jvm_args);
        }
        if let Err(error) = self.db.servers().update(&record).await {
            return Err(name_conflict(error, record.name));
        }
        tracing::info!(id = %record.id, "server updated");
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove(&self, server: &str) -> Result<(), ServerError> {
        let record = self.find(server).await?;
        if self.session(record.id).status().is_active() {
            return Err(ServerError::Running);
        }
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
        self.sessions().by_id.remove(&record.id);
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
        self.write_properties(record.id, &properties).await?;
        tracing::info!(id = %record.id, changed = changes.len(), "server properties updated");
        Ok(entries(&properties))
    }

    pub(super) fn dir(&self, id: Uuid) -> PathBuf {
        self.root.join(id.to_string())
    }

    pub(super) fn session(&self, id: Uuid) -> Arc<Session> {
        self.sessions().by_id.entry(id).or_default().clone()
    }

    pub(super) fn begin(&self, id: Uuid) -> Result<(Arc<Session>, Requests), ServerError> {
        let mut sessions = self.sessions();
        if sessions.closing {
            return Err(ServerError::ShuttingDown);
        }
        let session = sessions.by_id.entry(id).or_default().clone();
        let requests = session.begin()?;
        Ok((session, requests))
    }

    pub(super) fn close(&self) -> Vec<Arc<Session>> {
        let mut sessions = self.sessions();
        sessions.closing = true;
        sessions.by_id.values().cloned().collect()
    }

    pub(super) fn accept_starts(&self) -> Result<(), ServerError> {
        if self.sessions().closing {
            return Err(ServerError::ShuttingDown);
        }
        Ok(())
    }

    fn sessions(&self) -> MutexGuard<'_, Sessions> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn describe(&self, record: ServerRecord) -> Server {
        Server {
            status: self.session(record.id).status(),
            id: record.id,
            name: record.name,
            software: record.software,
            game_version: record.game_version,
            memory_max: record.memory_max,
            jvm_args: record.jvm_args.0,
            created_at: record.created_at,
        }
    }

    pub(super) async fn find(&self, server: &str) -> Result<ServerRecord, ServerError> {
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

    pub(super) async fn read_properties(&self, id: Uuid) -> Result<Properties, ServerError> {
        let path = self.dir(id).join(PROPERTIES_FILE);
        match tokio::fs::read(&path).await {
            Ok(bytes) => Ok(Properties::decode(&bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Properties::decode(&[])),
            Err(error) => Err(ServerError::io(&path)(error)),
        }
    }

    pub(super) async fn write_properties(
        &self,
        id: Uuid,
        properties: &Properties,
    ) -> Result<(), ServerError> {
        let path = self.dir(id).join(PROPERTIES_FILE);
        fs::write_atomic(&path, &properties.encode())
            .await
            .map_err(ServerError::io(&path))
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
