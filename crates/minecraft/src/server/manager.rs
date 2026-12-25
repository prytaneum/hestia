use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::Utc;
use common::pagination::{Page, Paginated};
use common::text::label;
use db::daemon::ServerRecord;
use db::{DaemonDatabase, DbError, Json, Repository};
use tokio::sync::{Mutex as AsyncMutex, broadcast, watch};
use uuid::Uuid;

use super::ports::{PortHolder, assign};
use super::properties::PropertiesFiles;
use super::provider::Providers;
use super::session::Session;
use super::shim::Shims;
use super::{
    JavaVersions, NewServer, Ports, Property, Server, ServerError, ServerEvent, ServerIcon,
    ServerProcess, ServerStatus, ServerToolkit, ServerUpdate, Software, SoftwareVersion,
};
use crate::content::Content;
use crate::core::fs::{self, Locks};
use crate::core::properties::Properties;
use crate::loader::GameVersion;
use crate::profiles::Profiles;

const DEFAULT_MEMORY_MAX: u32 = 2048;
const MAX_LABEL_CHARS: usize = 64;
const MAX_KEY_CHARS: usize = 256;
pub(super) const REMOVED: &str = ".removed";
const EVENT_CAPACITY: usize = 256;

pub struct ServerManager {
    pub(super) providers: Providers,
    pub(super) shims: Shims,
    pub(super) db: DaemonDatabase,
    pub(super) content: Arc<Content>,
    pub(super) mod_manifests: Vec<&'static str>,
    pub(super) root: PathBuf,
    pub(super) backups: PathBuf,
    pub(super) turns: Locks<Uuid>,
    pub(super) player_turns: Locks<Uuid>,
    pub(super) profiles: Profiles,
    pub(super) running_tasks: Mutex<HashSet<Uuid>>,
    pub(super) tasks_changed: watch::Sender<()>,
    pub(super) properties: Arc<PropertiesFiles>,
    pub(super) editing: AsyncMutex<()>,
    sessions: Mutex<Sessions>,
    events: broadcast::Sender<ServerEvent>,
}

#[derive(Default)]
struct Sessions {
    closing: bool,
    by_id: HashMap<Uuid, Arc<Session>>,
}

impl Sessions {
    fn open(&mut self, id: Uuid, events: &broadcast::Sender<ServerEvent>) -> Arc<Session> {
        self.by_id
            .entry(id)
            .or_insert_with(|| Arc::new(Session::new(id, events.clone())))
            .clone()
    }
}

impl ServerManager {
    pub fn new(
        db: DaemonDatabase,
        root: PathBuf,
        backups: PathBuf,
        toolkit: ServerToolkit,
    ) -> Self {
        let properties = Arc::new(PropertiesFiles::default());
        Self {
            profiles: Profiles::new(toolkit.jvm.http.clone()),
            mod_manifests: toolkit.jvm.loaders.mod_manifests(),
            providers: Providers::new(toolkit.jvm, properties.clone()),
            shims: toolkit.shims,
            content: toolkit.content,
            db,
            root,
            backups,
            turns: Locks::default(),
            player_turns: Locks::default(),
            running_tasks: Mutex::default(),
            tasks_changed: watch::Sender::new(()),
            properties,
            editing: AsyncMutex::default(),
            sessions: Mutex::default(),
            events: broadcast::Sender::new(EVENT_CAPACITY),
        }
    }

    pub async fn list(&self, page: Page) -> Result<Paginated<Server>, ServerError> {
        let records = self.db.servers().list(page).await?;
        Ok(records.map(|record| self.describe(record)))
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ServerEvent> {
        self.events.subscribe()
    }

    pub(super) fn emit(&self, event: ServerEvent) {
        let _ = self.events.send(event);
    }

    pub async fn statuses(&self) -> Result<Vec<(Uuid, ServerStatus)>, ServerError> {
        let records = self.db.servers().all().await?;
        Ok(records
            .into_iter()
            .map(|record| (record.id, self.session(record.id).status()))
            .collect())
    }

    pub async fn processes(&self) -> Result<Vec<ServerProcess>, ServerError> {
        let records = self.db.servers().all().await?;
        Ok(records
            .into_iter()
            .map(|record| ServerProcess {
                process: self.session(record.id).process(),
                id: record.id,
                name: record.name,
            })
            .collect())
    }

    pub async fn get(&self, server: &str) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip_all, fields(name = %new.name, software = %new.software))]
    pub async fn create(&self, new: NewServer) -> Result<Server, ServerError> {
        let name = self.free_name(&new.name).await?;
        let game_version =
            label(&new.game_version, MAX_LABEL_CHARS).ok_or(ServerError::InvalidGameVersion)?;
        if !new.eula {
            return Err(ServerError::EulaNotAccepted);
        }
        let software_version = self
            .providers
            .choose(&new.software, &game_version, new.software_version)
            .await?;

        let record = ServerRecord {
            id: Uuid::new_v4(),
            name,
            software: new.software,
            software_version,
            game_version,
            ports: Json(Ports::new()),
            memory_max: new.memory_max.unwrap_or(DEFAULT_MEMORY_MAX),
            jvm_args: Json(new.jvm_args),
            java: None,
            restart_on_crash: true,
            icon: None,
            created_at: Utc::now(),
        };
        let record = self.enroll(record, new.ports).await?;
        tracing::info!(id = %record.id, "server created");
        Ok(self.describe(record))
    }

    pub(super) async fn enroll(
        &self,
        mut record: ServerRecord,
        ports: Ports,
    ) -> Result<ServerRecord, ServerError> {
        let _guard = self.editing.lock().await;
        record.ports = Json(self.assign_ports(&record, ports).await?);
        let dir = self.dir(record.id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(ServerError::io(&dir))?;
        if let Err(error) = self.db.servers().insert(&record).await {
            fs::discard(&dir).await;
            return Err(name_conflict(error, record.name));
        }
        Ok(record)
    }

    #[tracing::instrument(skip(self, update))]
    pub async fn update(&self, server: &str, update: ServerUpdate) -> Result<Server, ServerError> {
        let name = update
            .name
            .map(|name| label(&name, MAX_LABEL_CHARS).ok_or(ServerError::InvalidName))
            .transpose()?;
        let game_version = update
            .game_version
            .map(|version| label(&version, MAX_LABEL_CHARS).ok_or(ServerError::InvalidGameVersion))
            .transpose()?;

        let mut record = self.find(server).await?;
        let mut hold = None;
        let _guard = loop {
            let software = update
                .software
                .clone()
                .unwrap_or_else(|| record.software.clone());
            if hold.is_none() && software != record.software {
                hold = Some(self.hold(record.id).await?);
            }
            let moved =
                hold.is_some() || game_version.is_some() || update.software_version.is_some();
            let game = game_version
                .clone()
                .unwrap_or_else(|| record.game_version.clone());
            let software_version = if moved {
                self.providers
                    .choose(&software, &game, update.software_version.clone())
                    .await?
            } else {
                None
            };
            let guard = self.editing.lock().await;
            record = self.record(record.id).await?;
            if !moved {
                break guard;
            }
            if (hold.is_some() || record.software == software)
                && (game_version.is_some() || record.game_version == game)
            {
                record.software = software;
                record.game_version = game;
                record.software_version = software_version;
                break guard;
            }
        };
        if let Some(name) = name {
            record.name = name;
        }
        if hold.is_some() || !update.ports.is_empty() {
            record.ports = Json(self.assign_ports(&record, update.ports).await?);
        }
        if let Some(memory_max) = update.memory_max {
            record.memory_max = memory_max;
        }
        if let Some(jvm_args) = update.jvm_args {
            record.jvm_args = Json(jvm_args);
        }
        if let Some(java) = update.java {
            record.java = java;
        }
        if let Some(restart_on_crash) = update.restart_on_crash {
            record.restart_on_crash = restart_on_crash;
        }
        if let Err(error) = self.db.servers().update(&record).await {
            return Err(name_conflict(error, record.name));
        }
        tracing::info!(id = %record.id, "server updated");
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove(&self, server: &str, backups: bool) -> Result<(), ServerError> {
        let record = self.find(server).await?;
        let _held = self.claim(record.id, Session::hold)?;
        let dir = self.dir(record.id);
        let trash = self.root.join(format!("{}{REMOVED}", record.id));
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
        self.forget(record.id);
        if backups {
            for backup in self.db.backups().of(&record.id).await? {
                self.discard_backup(&backup).await?;
            }
        }
        tracing::info!(id = %record.id, "server removed");
        Ok(())
    }

    pub fn software(&self) -> Vec<Software> {
        self.providers
            .all()
            .map(|provider| {
                let profile = provider.profile();
                Software {
                    id: profile.id.to_owned(),
                    name: profile.name.to_owned(),
                    root_file: profile.root_file,
                    evidence: profile.evidence,
                    content: profile.kinds,
                    loaders: profile.loaders,
                }
            })
            .collect()
    }

    pub async fn software_game_versions(
        &self,
        software: &str,
    ) -> Result<Vec<GameVersion>, ServerError> {
        self.providers.get(software)?.game_versions().await
    }

    pub async fn software_versions(
        &self,
        software: &str,
        game_version: &str,
    ) -> Result<Vec<SoftwareVersion>, ServerError> {
        self.providers.get(software)?.versions(game_version).await
    }

    pub async fn java_versions(&self, server: &str) -> Result<Option<JavaVersions>, ServerError> {
        let record = self.find(server).await?;
        self.providers
            .get(&record.software)?
            .java_versions(&record.game_version)
            .await
    }

    pub async fn software_update(
        &self,
        server: &str,
    ) -> Result<Option<SoftwareVersion>, ServerError> {
        let record = self.find(server).await?;
        let Some(installed) = &record.software_version else {
            return Ok(None);
        };
        if self.stored_pack(record.id).await?.is_some() {
            return Ok(None);
        }
        self.providers
            .update(&record.software, &record.game_version, installed)
            .await
    }

    pub async fn properties(&self, server: &str) -> Result<Vec<Property>, ServerError> {
        let record = self.find(server).await?;
        let properties = self.properties.read(&self.dir(record.id)).await?;
        self.entries(&record, properties).await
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
        if let Some(key) = self
            .providers
            .get(&record.software)?
            .profile()
            .ports
            .iter()
            .flat_map(|spec| spec.keys)
            .find(|key| changes.contains_key(**key))
        {
            return Err(ServerError::ManagedProperty(key));
        }
        let properties = self
            .properties
            .edit(&self.dir(record.id), |properties| {
                for (key, value) in &changes {
                    match value {
                        Some(value) => properties.set(key, value),
                        None => properties.remove(key),
                    }
                }
                true
            })
            .await?;
        tracing::info!(id = %record.id, changed = changes.len(), "server properties updated");
        self.entries(&record, properties).await
    }

    async fn entries(
        &self,
        record: &ServerRecord,
        properties: Properties,
    ) -> Result<Vec<Property>, ServerError> {
        let ports = self.profile(record)?.ports;
        Ok(self
            .with_defaults(record, properties)
            .await?
            .entries()
            .map(|(key, value)| Property {
                managed: ports.iter().any(|spec| spec.keys.contains(&key.as_str())),
                key,
                value,
            })
            .collect())
    }

    pub(super) async fn with_defaults(
        &self,
        record: &ServerRecord,
        mut properties: Properties,
    ) -> Result<Properties, ServerError> {
        let provider = self.providers.get(&record.software)?;
        let defaults = provider
            .default_properties(&record.game_version)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(id = %record.id, %error, "default properties unavailable");
                Vec::new()
            });
        for (key, value) in defaults {
            if properties.get(key).is_none() {
                properties.set(key, value);
            }
        }
        Ok(properties)
    }

    pub(super) async fn assign_ports(
        &self,
        record: &ServerRecord,
        requested: Ports,
    ) -> Result<Ports, ServerError> {
        let used = self.used_ports(Some(record.id)).await?;
        assign(
            self.providers.get(&record.software)?.profile().ports,
            &record.name,
            record.ports.0.clone(),
            requested,
            used,
        )
    }

    pub(super) async fn used_ports(
        &self,
        except: Option<Uuid>,
    ) -> Result<HashMap<u16, PortHolder>, ServerError> {
        Ok(self
            .db
            .servers()
            .ports()
            .await?
            .into_iter()
            .filter(|(id, ..)| Some(*id) != except)
            .flat_map(|(_, server, ports)| {
                ports.0.into_iter().map(move |(name, port)| {
                    let server = server.clone();
                    (port, PortHolder { server, name })
                })
            })
            .collect())
    }

    pub(super) fn dir(&self, id: Uuid) -> PathBuf {
        self.root.join(id.to_string())
    }

    pub(super) fn session(&self, id: Uuid) -> Arc<Session> {
        self.sessions().open(id, &self.events)
    }

    pub(super) fn claim<T>(
        &self,
        id: Uuid,
        claim: impl FnOnce(&Arc<Session>) -> Result<T, ServerError>,
    ) -> Result<(Arc<Session>, T), ServerError> {
        let mut sessions = self.sessions();
        if sessions.closing {
            return Err(ServerError::ShuttingDown);
        }
        let session = sessions.open(id, &self.events);
        let claimed = claim(&session)?;
        Ok((session, claimed))
    }

    pub(super) fn is_closing(&self) -> bool {
        self.sessions().closing
    }

    pub(super) fn close(&self) -> Vec<Arc<Session>> {
        let mut sessions = self.sessions();
        sessions.closing = true;
        sessions.by_id.values().cloned().collect()
    }

    pub(super) fn forget(&self, id: Uuid) {
        self.sessions().by_id.remove(&id);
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
            software_version: record.software_version,
            game_version: record.game_version,
            ports: record.ports.0,
            memory_max: record.memory_max,
            jvm_args: record.jvm_args.0,
            java: record.java,
            restart_on_crash: record.restart_on_crash,
            icon: record.icon.as_deref().and_then(ServerIcon::stored),
            created_at: record.created_at,
        }
    }

    pub(super) async fn free_name(&self, name: &str) -> Result<String, ServerError> {
        let name = label(name, MAX_LABEL_CHARS).ok_or(ServerError::InvalidName)?;
        match self.db.servers().by_name(&name).await? {
            Some(_) => Err(ServerError::NameTaken(name)),
            None => Ok(name),
        }
    }

    pub(super) async fn record(&self, id: Uuid) -> Result<ServerRecord, ServerError> {
        self.db
            .servers()
            .get(&id)
            .await?
            .ok_or_else(|| ServerError::UnknownServer(id.to_string()))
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
}

pub(super) fn name_conflict(error: DbError, name: String) -> ServerError {
    if error.is_unique_violation() {
        ServerError::NameTaken(name)
    } else {
        error.into()
    }
}
