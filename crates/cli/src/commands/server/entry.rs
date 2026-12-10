//! Finding a server and rendering one.

use anyhow::{bail, Context, Result};
use client::proto::entry::{ProcessInfo, ProcessState};
use client::proto::error::EntryKind;
use client::proto::server::{
    JvmArgsSource, PortProtocol, ServerDetails, ServerInfo, ServerPingResult, ServerPort,
};
use client::Client;
use serde_json::json;

use crate::commands::updates::{update_counts, updates_cell};
use crate::support::catalogue::edition_label;
use crate::support::cells::disk_rows;
use crate::support::entry::find_by_reference;
use crate::support::names::Names;
use crate::ui::{self, Cell, View};

pub(super) async fn require(client: &Client, reference: &str) -> Result<ServerInfo> {
    let servers = client.server().list().await?;
    if servers.is_empty() {
        bail!("no servers yet (hestia server create)");
    }
    find_by_reference(servers, reference, |s| (&s.id, &s.name))
        .with_context(|| format!("no server matches '{reference}'"))
}

pub(super) fn running_process(info: &ServerInfo) -> Option<ProcessInfo> {
    info.process
        .clone()
        .filter(|p| p.state == ProcessState::Running)
}

pub(super) async fn list(client: &Client) -> Result<()> {
    let servers = client.server().list().await?;
    if servers.is_empty() {
        return ui::show(View::empty("no servers yet (hestia server create)"));
    }
    let names = Names::flavors(client, EntryKind::Server).await?;
    let updates = update_counts(client, EntryKind::Server).await;
    let rows = servers
        .iter()
        .map(|s| {
            vec![
                s.name.clone().into(),
                names.show(&s.flavor).into(),
                Cell::token(edition_label(s.edition), &s.edition),
                s.game_version.clone().into(),
                Cell::maybe(s.loader_version.clone(), "-"),
                address(s.game_port).into(),
                state_cell(s),
                updates_cell(&updates, &s.id),
            ]
        })
        .collect();
    ui::show(View::table(
        "servers",
        [
            "NAME", "FLAVOR", "EDITION", "VERSION", "LOADER", "ADDRESS", "STATE", "UPDATES",
        ],
        rows,
    ))
}

pub(super) async fn show_status(
    client: &Client,
    info: &ServerInfo,
    ping: Option<&ServerPingResult>,
    updates: usize,
) -> Result<()> {
    let names = Names::flavors(client, EntryKind::Server).await?;
    let mut rows = vec![
        ("name", Cell::from(info.name.clone())),
        ("id", info.id.clone().into()),
        ("flavor", names.show(&info.flavor).into()),
        (
            "edition",
            Cell::token(edition_label(info.edition), &info.edition),
        ),
        ("version", info.game_version.clone().into()),
        ("loader", Cell::maybe(info.loader_version.clone(), "-")),
        ("address", address(info.game_port).into()),
        (
            "console",
            Cell::flag(
                info.console,
                if info.console { "yes" } else { "on next start" },
            ),
        ),
        ("state", state_cell(info)),
    ];
    if let Some(java) = info.java_major {
        rows.insert(6, ("java", Cell::count(java)));
    }
    if let Some(ports) = ports_label(&info.ports) {
        rows.push(("ports", Cell::typed(ports, &info.ports)));
    }
    if let Some(ping) = ping {
        rows.push((
            "players",
            Cell::typed(
                format!("{}/{}", ping.players_online, ping.players_max),
                json!({ "online": ping.players_online, "max": ping.players_max }),
            ),
        ));
        if !ping.motd.is_empty() {
            rows.push(("motd", ping.motd.clone().into()));
        }
    }
    if updates > 0 {
        rows.push((
            "updates",
            Cell::typed(format!("{updates} content update(s)"), updates),
        ));
    }
    ui::show(View::detail(rows))
}

pub(super) async fn show_info(client: &Client, info: &ServerDetails) -> Result<()> {
    let names = Names::flavors(client, EntryKind::Server).await?;
    let mut rows = vec![
        ("name", Cell::from(info.name.clone())),
        ("id", info.id.clone().into()),
        ("flavor", names.show(&info.flavor).into()),
        ("version", info.game_version.clone().into()),
        ("loader", Cell::maybe(info.loader_version.clone(), "-")),
        ("address", address(info.game_port).into()),
    ];
    if let Some(java) = info.java_major {
        rows.insert(5, ("java", Cell::count(java)));
        rows.push(("jvm args", jvm_args_cell(info)));
    }
    rows.extend(disk_rows(info.disk_bytes, &info.disk_breakdown));
    rows.push(("folder", info.entry_dir.clone().into()));
    rows.push(("data", info.data_dir.clone().into()));
    ui::show(View::detail(rows))?;
    ui::show_warnings(&info.warnings)
}

/// The flags the server starts with and which layer they came from.
fn jvm_args_cell(info: &ServerDetails) -> Cell {
    let source = match info.jvm_args_source {
        JvmArgsSource::None => return Cell::absent("-"),
        JvmArgsSource::Entry => "set here",
        JvmArgsSource::Defaults => "from defaults.jvm-args",
        JvmArgsSource::Flavor => "recommended by the flavor",
    };
    Cell::typed(
        format!("{} ({source})", info.jvm_args.join(" ")),
        json!({ "args": info.jvm_args, "source": info.jvm_args_source }),
    )
}

/// Only a server binding a second port (Bedrock) has more than its address to say.
fn ports_label(ports: &[ServerPort]) -> Option<String> {
    (ports.len() > 1).then(|| {
        ports
            .iter()
            .map(|p| {
                let protocol = match p.protocol {
                    PortProtocol::Tcp => "tcp",
                    PortProtocol::Udp => "udp",
                };
                format!("{}/{protocol}", p.port)
            })
            .collect::<Vec<_>>()
            .join(", ")
    })
}

fn address(game_port: u16) -> String {
    format!("localhost:{game_port}")
}

/// `--json` carries the process's own state token, `stopped` when it never started.
fn state_cell(info: &ServerInfo) -> Cell {
    if !info.ready {
        return Cell::token("provisioning", &"provisioning");
    }
    match &info.process {
        Some(p) if p.state == ProcessState::Running => {
            Cell::token(format!("running (pid {})", p.pid), &p.state)
        }
        Some(p) => Cell::token("stopped", &p.state),
        None => Cell::token("stopped", &"stopped"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(port: u16, protocol: PortProtocol) -> ServerPort {
        ServerPort { port, protocol }
    }

    #[test]
    fn only_a_second_port_is_worth_a_ports_row() {
        assert_eq!(ports_label(&[port(25565, PortProtocol::Tcp)]), None);
        assert_eq!(
            ports_label(&[
                port(19132, PortProtocol::Tcp),
                port(19133, PortProtocol::Udp)
            ])
            .as_deref(),
            Some("19132/tcp, 19133/udp")
        );
    }
}
