//! The server store: `<dir>/<slug>/` holds the `server.json` record, the managed
//! content directories and `backups/`, beside `data/`, the working directory the
//! game runs in.

pub(crate) mod backup;
mod config;
pub(crate) mod console;
mod ports;
mod schema;
mod tasks;

pub(crate) use ports::Ports;
pub use ports::{PortProbe, Transport};
pub use tasks::Schedule;

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use minecraft::data::properties;
use minecraft::launch::{self, LaunchPlan};
use proto::error::{EntryKind, ErrorInfo};
use proto::icon::EntryIcon;
use proto::minecraft::Edition;
use proto::profile::{ServerProfile, ServerRuntime};
use proto::server::ServerPort;
use proto::tasks::ServerTask;
use serde::{Deserialize, Serialize};

use crate::config::jvm::JavaSettings;
use crate::edition;
use crate::entry::{icon, Entry, Store};
use crate::game::materialize;
use common::schema::Document;

const DATA: &str = "data";

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RconConfig {
    pub port: u16,
    pub password: String,
}

/// Where a server is in its lifecycle, persisted so startup can tell the two
/// unfinished states apart.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ServerPhase {
    /// The create job is still provisioning files; nothing here is the user's.
    #[default]
    Provisioning,
    Ready,
    /// A version update is in flight over an entry that has a world, so it is
    /// never discarded; updating again recovers it.
    Updating,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ServerRecord {
    pub id: String,
    pub name: String,
    pub created_unix: i64,
    /// Fixed at create.
    #[serde(default)]
    pub edition: Edition,
    #[serde(default)]
    pub phase: ServerPhase,
    /// Claimed at create and never moved — players connect to it.
    pub game_port: u16,
    /// A Bedrock server's second UDP port (its NetherNet client port); claimed
    /// at first start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_port: Option<u16>,
    /// Claimed at first start; internal, so it may be reallocated freely.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rcon: Option<RconConfig>,
    #[serde(default)]
    pub jvm: JavaSettings,
    #[serde(default)]
    pub tasks: Vec<ServerTask>,
    pub profile: ServerProfile,
}

impl Document for ServerRecord {
    const NAME: &'static str = "server.json";
}

impl ServerRecord {
    pub fn ready(&self) -> bool {
        self.phase == ServerPhase::Ready
    }
}

impl Entry for ServerRecord {
    const KIND: EntryKind = EntryKind::Server;

    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

pub struct Servers {
    store: Store<ServerRecord>,
    probe: PortProbe,
}

impl Servers {
    pub fn new(dir: PathBuf) -> Self {
        Servers::with_probe(dir, ports::can_bind)
    }

    /// A store that asks `probe`, not the host, whether a port can be bound.
    pub fn with_probe(dir: PathBuf, probe: PortProbe) -> Self {
        Servers {
            store: Store::new(dir),
            probe,
        }
    }

    pub fn server_dir(&self, record: &ServerRecord) -> PathBuf {
        self.store.entry_dir(record)
    }

    pub fn data_dir(&self, record: &ServerRecord) -> PathBuf {
        self.server_dir(record).join(DATA)
    }

    pub fn icon(&self, record: &ServerRecord) -> Option<EntryIcon> {
        icon::read(&self.server_dir(record))
    }

    pub fn list(&self) -> Vec<ServerRecord> {
        self.store.list()
    }

    /// By id or name (any spelling that slugs the same).
    pub fn get(&self, reference: &str) -> Option<ServerRecord> {
        self.store.get(reference)
    }

    pub fn require(&self, reference: &str) -> Result<ServerRecord> {
        self.store.require(reference)
    }

    /// Every port the server binds, the game port first — what a user forwards.
    pub fn ports(&self, record: &ServerRecord) -> Vec<ServerPort> {
        edition::ports(record)
    }

    /// Register a server still `Provisioning`, claiming its game port.
    pub fn create(
        &self,
        name: &str,
        edition: Edition,
        profile: ServerProfile,
        port: Option<u16>,
    ) -> Result<ServerRecord> {
        let record = self.store.register(name, |id| {
            Ok(ServerRecord {
                id,
                name: name.to_string(),
                created_unix: common::now_unix(),
                edition,
                phase: ServerPhase::Provisioning,
                game_port: self.claim_game_port(port, edition)?,
                second_port: None,
                rcon: None,
                jvm: JavaSettings::default(),
                tasks: Vec::new(),
                profile,
            })
        })?;
        tracing::info!(id = %record.id, name, game_port = record.game_port, "server registered");
        Ok(record)
    }

    fn claim_game_port(&self, requested: Option<u16>, edition: Edition) -> Result<u16> {
        let ports = self.claimed_ports(None);
        let (base, transport) = edition::game_port_base(edition);
        match requested {
            Some(port) if ports.unavailable(port, transport) => {
                bail!(ErrorInfo::PortUnavailable { port })
            }
            Some(port) => Ok(port),
            None => ports.allocate(base, transport),
        }
    }

    /// Every port any server's record claims, except `exclude`'s own.
    fn claimed_ports(&self, exclude: Option<&str>) -> Ports {
        let claimed = self
            .list()
            .iter()
            .filter(|r| Some(r.id.as_str()) != exclude)
            .flat_map(|r| {
                [
                    Some(r.game_port),
                    r.second_port,
                    r.rcon.as_ref().map(|c| c.port),
                ]
            })
            .flatten()
            .collect();
        Ports::new(claimed, self.probe)
    }

    /// Reconcile `server.properties` with the record's claimed ports before a
    /// spawn.
    pub fn ensure_start_config(&self, id: &str) -> Result<ServerRecord> {
        self.store.mutate(id, |record| {
            let ports = self.claimed_ports(Some(&record.id));
            let file = self.data_dir(record).join(properties::PROPERTIES);
            edition::configure_start(record, &file, ports)?;
            Ok(record.clone())
        })
    }

    /// Create the data directory and record the EULA acceptance the caller
    /// obtained from the user.
    pub fn provision(&self, record: &ServerRecord) -> Result<()> {
        let data = self.data_dir(record);
        std::fs::create_dir_all(&data)
            .with_context(|| format!("cannot create {}", data.display()))?;
        materialize::validate_filename(record.profile.runtime.filename())?;
        edition::provision(record.edition, &data)?;
        tracing::info!(id = %record.id, "server provisioned");
        Ok(())
    }

    /// Swap the profile and mark the record `Updating` until
    /// [`Servers::finish_update`]. Returns the record and the jar it replaces.
    pub fn begin_update(&self, id: &str, profile: ServerProfile) -> Result<(ServerRecord, String)> {
        self.store.mutate(id, |record| {
            materialize::validate_filename(profile.runtime.filename())?;
            let previous_jar = record.profile.runtime.filename().to_string();
            record.profile = profile;
            record.phase = ServerPhase::Updating;
            Ok((record.clone(), previous_jar))
        })
    }

    pub fn finish_update(&self, record: &ServerRecord, previous_jar: &str) -> Result<ServerRecord> {
        if previous_jar != record.profile.runtime.filename() {
            let _ = std::fs::remove_file(self.data_dir(record).join(previous_jar));
        }
        tracing::info!(
            id = %record.id,
            version = %record.profile.game_version,
            loader = ?record.profile.loader_version,
            "server updated"
        );
        self.mark_ready(&record.id)
    }

    pub fn mark_ready(&self, id: &str) -> Result<ServerRecord> {
        self.mark_phase(id, ServerPhase::Ready)
    }

    pub fn mark_phase(&self, id: &str, phase: ServerPhase) -> Result<ServerRecord> {
        self.store.mutate(id, |record| {
            record.phase = phase;
            Ok(record.clone())
        })
    }

    /// Settle the records a crash left mid-lifecycle: a `Provisioning` one is a
    /// create that never finished and is discarded (it would hold its port for
    /// ever); an `Updating` one has a world and is kept. Returns the names
    /// discarded.
    pub fn reconcile(&self) -> Vec<String> {
        let mut discarded = Vec::new();
        for record in self.list() {
            match record.phase {
                ServerPhase::Ready => {}
                ServerPhase::Updating => tracing::warn!(
                    id = %record.id,
                    name = %record.name,
                    "server was mid-update when the daemon stopped; update it again to finish"
                ),
                ServerPhase::Provisioning => {
                    tracing::warn!(
                        id = %record.id,
                        name = %record.name,
                        "discarding a server whose create never finished"
                    );
                    match self.remove(&record.id) {
                        Ok(_) => discarded.push(record.name),
                        Err(e) => tracing::warn!(
                            id = %record.id,
                            error = format!("{e:#}"),
                            "cannot discard an unprovisioned server"
                        ),
                    }
                }
            }
        }
        discarded
    }

    /// The caller guarantees the server is stopped and not busy.
    pub fn rename(&self, reference: &str, new_name: &str) -> Result<ServerRecord> {
        self.store.rename(reference, new_name)
    }

    /// False when no server matches.
    pub fn remove(&self, reference: &str) -> Result<bool> {
        self.store.remove(reference)
    }

    /// `java` is the runtime a Java server launches on; a native one ignores it.
    pub fn launch_plan(
        &self,
        record: &ServerRecord,
        java: Option<&Path>,
        jvm: &JavaSettings,
    ) -> Result<LaunchPlan> {
        let dir = self.data_dir(record);
        match &record.profile.runtime {
            ServerRuntime::Java { jar, launch, .. } => {
                let java = java.context("a Java server needs a resolved Java runtime")?;
                Ok(launch::server_plan(jar, launch, java, &dir, jvm.flags()))
            }
            ServerRuntime::Native {
                executable, env, ..
            } => Ok(launch::native_plan(executable, env, &dir)),
        }
    }
}
