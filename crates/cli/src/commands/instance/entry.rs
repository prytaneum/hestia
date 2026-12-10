//! Finding an instance and rendering one.

use anyhow::{bail, Context, Result};
use client::proto::entry::{ProcessInfo, ProcessState};
use client::proto::error::EntryKind;
use client::proto::instance::{InstanceDetails, InstanceInfo};
use client::Client;

use crate::commands::updates::{update_counts, updates_cell};
use crate::support::cells::{disk_rows, last_played_cell};
use crate::support::entry::find_by_reference;
use crate::support::names::Names;
use crate::ui::{self, Cell, View};

fn find(instances: Vec<InstanceInfo>, reference: &str) -> Result<InstanceInfo> {
    find_by_reference(instances, reference, |i| (&i.id, &i.name))
        .with_context(|| format!("no instance matches '{reference}'"))
}

/// One instance by name or id (any spelling that slugs the same).
pub(super) async fn fetch(client: &Client, reference: &str) -> Result<InstanceInfo> {
    find(client.instance().list().await?, reference)
}

/// [`fetch`], saying so first when there is no instance at all.
pub(super) async fn require(client: &Client, reference: &str) -> Result<InstanceInfo> {
    let instances = client.instance().list().await?;
    if instances.is_empty() {
        bail!("no instances yet (hestia instance create)");
    }
    find(instances, reference)
}

/// The sequence suffix of a session's process id (`instance-modded_2` → `2`),
/// which `--session` takes.
pub(super) fn session_handle(process_id: &str) -> &str {
    process_id.rsplit('_').next().unwrap_or(process_id)
}

/// The full process id of a `--session` argument (the handle or the id).
pub(super) fn resolve_session(info: &InstanceInfo, input: &str) -> Result<String> {
    info.sessions
        .iter()
        .find(|s| s.id == input || session_handle(&s.id) == input)
        .map(|s| s.id.clone())
        .with_context(|| {
            let running: Vec<&str> = info
                .sessions
                .iter()
                .filter(|s| s.state == ProcessState::Running)
                .map(|s| session_handle(&s.id))
                .collect();
            let listed = if running.is_empty() {
                "none running".to_string()
            } else {
                running.join(", ")
            };
            format!(
                "instance '{}' has no session '{input}' (running: {listed})",
                info.name
            )
        })
}

pub(super) async fn list(client: &Client) -> Result<()> {
    let instances = client.instance().list().await?;
    if instances.is_empty() {
        return ui::show(View::empty("no instances yet (hestia instance create)"));
    }
    let names = Names::flavors(client, EntryKind::Instance).await?;
    let updates = update_counts(client, EntryKind::Instance).await;
    let rows = instances
        .iter()
        .map(|i| {
            vec![
                i.name.clone().into(),
                names.show(&i.flavor).into(),
                i.game_version.clone().into(),
                Cell::maybe(i.loader_version.clone(), "-"),
                sessions_cell(&i.sessions),
                last_played_cell(i.last_played_unix),
                updates_cell(&updates, &i.id),
            ]
        })
        .collect();
    ui::show(View::table(
        "instances",
        [
            "NAME",
            "FLAVOR",
            "VERSION",
            "LOADER",
            "STATE",
            "LAST PLAYED",
            "UPDATES",
        ],
        rows,
    ))
}

pub(super) async fn show_info(client: &Client, info: &InstanceInfo) -> Result<()> {
    let names = Names::flavors(client, EntryKind::Instance).await?;
    ui::show(View::detail([
        ("name", Cell::from(info.name.clone())),
        ("id", info.id.clone().into()),
        ("flavor", names.show(&info.flavor).into()),
        ("version", info.game_version.clone().into()),
        ("loader", Cell::maybe(info.loader_version.clone(), "-")),
        ("java", Cell::count(info.java_major)),
        ("state", sessions_cell(&info.sessions)),
        ("last played", last_played_cell(info.last_played_unix)),
        ("playtime", playtime_cell(info.playtime_seconds)),
    ]))?;
    show_sessions(&info.sessions)
}

pub(super) async fn show_detail(
    client: &Client,
    info: &InstanceDetails,
    sessions: &[ProcessInfo],
) -> Result<()> {
    let names = Names::flavors(client, EntryKind::Instance).await?;
    let mut rows = vec![
        ("name", Cell::from(info.name.clone())),
        ("id", info.id.clone().into()),
        ("flavor", names.show(&info.flavor).into()),
        ("version", info.game_version.clone().into()),
        ("loader", Cell::maybe(info.loader_version.clone(), "-")),
        ("java", Cell::count(info.java_major)),
        ("state", sessions_cell(sessions)),
        ("last played", last_played_cell(info.last_played_unix)),
        ("playtime", playtime_cell(info.playtime_seconds)),
    ];
    rows.extend(disk_rows(info.disk_bytes, &info.disk_breakdown));
    rows.push(("folder", info.entry_dir.clone().into()));
    rows.push(("data", info.data_dir.clone().into()));
    ui::show(View::detail(rows))?;
    show_sessions(sessions)
}

fn show_sessions(sessions: &[ProcessInfo]) -> Result<()> {
    if !sessions.is_empty() {
        let rows = sessions
            .iter()
            .map(|s| {
                vec![
                    Cell::from(session_handle(&s.id)),
                    Cell::count(s.pid),
                    Cell::token(s.state.to_string(), &s.state),
                ]
            })
            .collect();
        ui::show(View::table("sessions", ["SESSION", "PID", "STATE"], rows))?;
    }
    Ok(())
}

/// The count of running sessions, or `stopped`; `--json` carries `running` or `stopped`.
fn sessions_cell(sessions: &[ProcessInfo]) -> Cell {
    let running = sessions
        .iter()
        .filter(|p| p.state == ProcessState::Running)
        .count();
    match running {
        0 => Cell::token("stopped", &"stopped"),
        1 => Cell::token("running", &"running"),
        n => Cell::token(format!("running ({n} sessions)"), &"running"),
    }
}

fn playtime_cell(seconds: i64) -> Cell {
    Cell::seconds(seconds.max(0) as u64, playtime_label(seconds))
}

/// `3h 20m`, `12m`, `-` when zero.
fn playtime_label(seconds: i64) -> String {
    let seconds = seconds.max(0);
    if seconds == 0 {
        return "-".to_string();
    }
    let (h, m) = (seconds / 3600, (seconds % 3600) / 60);
    match (h, m) {
        (0, 0) => "<1m".to_string(),
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}
