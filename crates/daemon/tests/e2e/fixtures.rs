use std::path::{Path, PathBuf};

use client::Client;

use crate::harness::Daemon;

#[path = "../../../host/tests/fixture/png.rs"]
pub(crate) mod png;
#[path = "../../../host/tests/fixture/servers.rs"]
pub(crate) mod servers;
#[path = "../../../host/tests/fixture/service.rs"]
pub(crate) mod service;
#[path = "../../../host/tests/fixture/workspace.rs"]
pub(crate) mod workspace;
use servers::{SERVERS_COMMANDS, SERVERS_MANIFEST};
use service::service_guest;

#[path = "../../../host/tests/fixture/repository.rs"]
pub(crate) mod publisher;

pub(crate) fn run_of(
    id: &str,
    plugin: &str,
    command: &str,
) -> client::proto::plugin::PluginRunParams {
    client::proto::plugin::PluginRunParams {
        id: id.into(),
        plugin: plugin.into(),
        command: command.into(),
        args: "{}".into(),
        locale: None,
    }
}

pub(crate) async fn set_developer(client: &Client, on: bool) {
    client
        .config()
        .set("plugins.developer", serde_json::json!(on))
        .await
        .expect("config.set");
}

pub(crate) async fn install_tour(
    daemon: &Daemon,
    client: &Client,
    id: &str,
    commands: &[&str],
) -> PathBuf {
    install_tour_with(daemon, client, id, commands, "", &[]).await
}

pub(crate) async fn install_tour_with(
    daemon: &Daemon,
    client: &Client,
    id: &str,
    commands: &[&str],
    extra: &str,
    members: &[(&str, &str)],
) -> PathBuf {
    let package = daemon.home.join(format!("pkg-{id}"));
    std::fs::create_dir_all(&package).unwrap();
    let declared: String = commands
        .iter()
        .map(|name| format!("[[commands]]\nname = \"{name}\"\n"))
        .collect();
    std::fs::write(
        package.join("plugin.toml"),
        format!("id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\n{extra}{declared}"),
    )
    .unwrap();
    for (name, text) in members {
        let path = package.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::copy(service_guest("tour"), package.join("plugin.wasm")).unwrap();
    let data = host::sandbox_root(&daemon.home).join(id);
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("mode"), "free").unwrap();
    let path = package.to_string_lossy().into_owned();
    let inspection = client.plugin().inspect(&path).await.expect("inspect");
    client
        .plugin()
        .install(&path, &inspection.approval_digest, Default::default())
        .await
        .expect("install");
    data
}

pub(crate) fn write_server(home: &Path, id: &str, port: u16) {
    write_server_of(home, id, port, "vanilla");
}

pub(crate) fn write_server_of(home: &Path, id: &str, port: u16, flavor: &str) {
    let dir = home.join("servers").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("server.json"),
        serde_json::json!({
            "id": id,
            "name": id,
            "createdUnix": 1,
            "gamePort": port,
            "phase": "ready",
            "profile": {
                "flavor": flavor,
                "gameVersion": "1.21",
                "runtime": {
                    "type": "java",
                    "jar": { "built": { "filename": "server.jar" } },
                    "launch": "jar",
                    "javaMajor": 21,
                    "jvmArgs": [],
                },
            },
        })
        .to_string(),
    )
    .unwrap();
}

pub(crate) async fn install_watcher(daemon: &Daemon, client: &Client, servers: &[&str]) -> PathBuf {
    install_watcher_with_icon(daemon, client, servers, None).await
}

pub(crate) async fn install_watcher_with_icon(
    daemon: &Daemon,
    client: &Client,
    servers: &[&str],
    icon: Option<&[u8]>,
) -> PathBuf {
    use client::proto::plugin::{Choice, EntryScope};

    let package = daemon.home.join("pkg-watcher");
    std::fs::create_dir_all(&package).unwrap();
    let commands: String = SERVERS_COMMANDS
        .iter()
        .chain(&["update"])
        .map(|name| format!("[[commands]]\nname = \"{name}\"\n"))
        .collect();
    let icon_key = match icon {
        Some(bytes) => {
            std::fs::write(package.join("icon.png"), bytes).unwrap();
            "icon = \"icon.png\"\n"
        }
        None => "",
    };
    std::fs::write(
        package.join("plugin.toml"),
        format!(
            "id = \"watcher\"\nname = \"watcher\"\nversion = \"0.1.0\"\n{icon_key}{}[permissions.\"servers:manage\"]\n{commands}",
            SERVERS_MANIFEST
        ),
    )
    .unwrap();
    std::fs::copy(service_guest("servers"), package.join("plugin.wasm")).unwrap();
    let path = package.to_string_lossy().into_owned();
    let inspection = client.plugin().inspect(&path).await.expect("inspect");
    let scoped = Choice {
        entries: EntryScope {
            all: false,
            ids: servers.iter().map(|id| id.to_string()).collect(),
        },
        ..Choice::default()
    };
    client
        .plugin()
        .install(&path, &inspection.approval_digest, scoped)
        .await
        .expect("install");
    host::sandbox_root(&daemon.home).join("watcher")
}
