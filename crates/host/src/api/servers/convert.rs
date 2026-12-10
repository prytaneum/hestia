use proto::backup::{BackupInfo, BackupKind};
use proto::files::FileEntry;
use proto::instance::WorldInfo;
use proto::minecraft::Edition;
use proto::process::ProcessState;
use proto::server::{ServerCreateParams, ServerDetails, ServerInfo, ServerPingResult};
use proto::tasks::{ServerTask, TaskAction};

use super::bindings::hestia::servers::types as wit;

mirror!(Edition, wit::Edition { Java, Bedrock });
mirror!(
    TaskAction,
    wit::TaskAction {
        Restart,
        Command,
        Backup
    }
);
map_variants!(BackupKind => wit::BackupKind { Manual, Scheduled, Update });

impl From<ServerInfo> for wit::Server {
    fn from(info: ServerInfo) -> Self {
        wit::Server {
            running: info
                .process
                .as_ref()
                .is_some_and(|process| process.state == ProcessState::Running),
            id: info.id,
            name: info.name,
            flavor: info.flavor,
            game_version: info.game_version,
            loader_version: info.loader_version,
            edition: info.edition.into(),
            ready: info.ready,
            game_port: info.game_port,
        }
    }
}

impl From<ServerDetails> for wit::ServerDetails {
    fn from(details: ServerDetails) -> Self {
        wit::ServerDetails {
            id: details.id,
            name: details.name,
            flavor: details.flavor,
            game_version: details.game_version,
            loader_version: details.loader_version,
            java_major: details.java_major,
            game_port: details.game_port,
            disk_bytes: details.disk_bytes,
        }
    }
}

impl From<ServerPingResult> for wit::PingReply {
    fn from(ping: ServerPingResult) -> Self {
        wit::PingReply {
            players_online: ping.players_online,
            players_max: ping.players_max,
            motd: ping.motd,
            version: ping.version,
        }
    }
}

impl From<WorldInfo> for wit::WorldInfo {
    fn from(world: WorldInfo) -> Self {
        wit::WorldInfo {
            folder: world.folder,
            name: world.name,
            version: world.version,
            hardcore: world.hardcore,
            size_bytes: world.size_bytes,
        }
    }
}

impl From<BackupInfo> for wit::Backup {
    fn from(backup: BackupInfo) -> Self {
        wit::Backup {
            id: backup.id,
            kind: backup.kind.into(),
            created_unix: backup.created_unix,
            size: backup.size,
        }
    }
}

impl From<ServerTask> for wit::Task {
    fn from(task: ServerTask) -> Self {
        wit::Task {
            id: task.id,
            action: task.action.into(),
            command: task.command,
            schedule: task.schedule,
            enabled: task.enabled,
            retention: task.retention,
            last_run_unix: task.last_run_unix,
        }
    }
}

impl From<wit::Task> for ServerTask {
    fn from(task: wit::Task) -> Self {
        ServerTask {
            id: task.id,
            action: task.action.into(),
            command: task.command,
            schedule: task.schedule,
            enabled: task.enabled,
            retention: task.retention,
            last_run_unix: task.last_run_unix,
            saved_by: None,
        }
    }
}

impl From<FileEntry> for wit::FileEntry {
    fn from(entry: FileEntry) -> Self {
        wit::FileEntry {
            name: entry.name,
            path: entry.path,
            dir: entry.dir,
            size: entry.size,
        }
    }
}

impl From<wit::NewServer> for ServerCreateParams {
    fn from(spec: wit::NewServer) -> Self {
        ServerCreateParams {
            name: spec.name,
            edition: spec.edition.into(),
            flavor: spec.flavor,
            version: spec.version,
            loader_version: spec.loader_version,
            eula: spec.eula,
            port: spec.port,
            ..ServerCreateParams::default()
        }
    }
}
