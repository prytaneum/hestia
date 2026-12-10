//! Entries as the daemon names and shows them.

use std::sync::Arc;

use engine::{Engine, InstanceRecord, ServerRecord};
use host::Plugins;
use proto::entry::ProcessInfo;
use proto::error::{EntryKind, EntryTarget, ErrorInfo};
use proto::instance::InstanceInfo;
use proto::plugin::EntryScope;
use proto::server::ServerInfo;
use proto::wire::server_process_id;

use super::Runtime;

/// An owned handle to a server or an instance: a job outlives the request that
/// named it.
pub struct Entry {
    pub kind: EntryKind,
    pub id: String,
    pub name: String,
}

impl From<ServerRecord> for Entry {
    fn from(record: ServerRecord) -> Self {
        Entry {
            kind: EntryKind::Server,
            id: record.id,
            name: record.name,
        }
    }
}

impl From<InstanceRecord> for Entry {
    fn from(record: InstanceRecord) -> Self {
        Entry {
            kind: EntryKind::Instance,
            id: record.id,
            name: record.name,
        }
    }
}

impl Entry {
    pub fn entry_ref(&self) -> engine::EntryRef<'_> {
        match self.kind {
            EntryKind::Server => engine::EntryRef::Server(&self.id),
            EntryKind::Instance => engine::EntryRef::Instance(&self.id),
        }
    }
}

pub fn entry_changed(plugins: &Arc<Plugins>, kind: EntryKind, id: &str) {
    match kind {
        EntryKind::Server => plugins.server_changed(id),
        EntryKind::Instance => plugins.instance_changed(id),
    }
}

pub fn stable_id(engine: &Engine, target: &EntryTarget) -> Result<String, ErrorInfo> {
    let found = match target.kind {
        EntryKind::Server => engine.servers().get(&target.entry).map(|r| r.id),
        EntryKind::Instance => engine.instances().get(&target.entry).map(|r| r.id),
    };
    found.ok_or_else(|| ErrorInfo::EntryNotFound {
        entry: target.kind,
        reference: target.entry.clone(),
    })
}

/// A plugin's entries scope with every reference turned into a stable id.
pub fn resolve_scope(engine: &Engine, scope: EntryScope) -> Result<EntryScope, ErrorInfo> {
    let scope = scope.normalised();
    if scope.all {
        return Ok(scope);
    }
    if scope.ids.len() > EntryScope::MAX_IDS {
        return Err(ErrorInfo::MalformedRequest {
            detail: format!(
                "an entries scope lists at most {} entries",
                EntryScope::MAX_IDS
            ),
        });
    }
    let ids = scope
        .ids
        .iter()
        .map(|reference| {
            let server = engine.servers().get(reference).map(|r| r.id);
            let instance = engine.instances().get(reference).map(|r| r.id);
            match (server, instance) {
                (Some(id), None) | (None, Some(id)) => Ok(id),
                (Some(_), Some(_)) => Err(ErrorInfo::MalformedRequest {
                    detail: format!("'{reference}' names a server and an instance; use its id"),
                }),
                (None, None) => Err(ErrorInfo::MalformedRequest {
                    detail: format!("no server or instance '{reference}'"),
                }),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(EntryScope { all: false, ids }.normalised())
}

pub fn server_info(
    engine: &Engine,
    record: ServerRecord,
    process: Option<ProcessInfo>,
) -> ServerInfo {
    let ready = record.ready();
    let accepts = engine.server_accepts(record.edition, &record.profile.flavor);
    let ports = engine.servers().ports(&record);
    let icon = engine.servers().icon(&record);
    let console = engine::has_console(&record);
    ServerInfo {
        id: record.id,
        name: record.name,
        flavor: record.profile.flavor,
        game_version: record.profile.game_version,
        loader_version: record.profile.loader_version,
        edition: record.edition,
        java_major: record.profile.runtime.java_major(),
        created_unix: record.created_unix,
        ready,
        game_port: record.game_port,
        ports,
        console,
        accepts,
        icon,
        process,
    }
}

pub fn instance_info(
    engine: &Engine,
    record: InstanceRecord,
    sessions: Vec<ProcessInfo>,
) -> InstanceInfo {
    let accepts = engine.instance_accepts(&record.profile.flavor);
    let icon = engine.instances().icon(&record);
    InstanceInfo {
        id: record.id,
        name: record.name,
        flavor: record.profile.flavor,
        game_version: record.profile.game_version,
        loader_version: record.profile.loader_version,
        java_major: record.profile.java_major,
        created_unix: record.created_unix,
        last_played_unix: record.last_played_unix,
        playtime_seconds: record.playtime_seconds,
        accepts,
        icon,
        sessions,
    }
}

impl Runtime {
    /// A server's record merged with its live process state (when started).
    pub fn server_view(&self, record: ServerRecord) -> ServerInfo {
        let process = self.processes.status(&server_process_id(&record.id));
        server_info(&self.engine, record, process)
    }

    pub fn instance_view(&self, record: InstanceRecord) -> InstanceInfo {
        let sessions = self.instance_sessions(&record.id);
        instance_info(&self.engine, record, sessions)
    }
}
