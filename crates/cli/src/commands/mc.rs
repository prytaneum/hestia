//! Shared helpers for the `server` and `instance` command trees: resolving a
//! flavor (interactively when not given) and rendering flavor/version lists.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use client::proto::backup::BackupInfo;
use client::proto::content::EntryUpdates;
use client::proto::disk::DiskBreakdown;
use client::proto::error::{EntryKind, EntryTarget, ErrorInfo};
use client::proto::instance::WorldInfo;
use client::proto::minecraft::{
    ConfigEntry, Edition, EditionCatalogue, Flavor, GameVersion, ProvisionPhase, ProvisionProgress,
    VersionKind,
};
use client::proto::process::{ProcessInfo, ProcessState};
use client::{Client, IpcError};

use crate::commands::content::format::kind_plural;
use crate::commands::names::Names;
use crate::ui::{self, Cell, Spinner, View};

pub fn disk_rows(total_bytes: u64, breakdown: &DiskBreakdown) -> [(&'static str, Cell); 5] {
    [
        ("disk", Cell::bytes(total_bytes)),
        ("disk worlds", Cell::bytes(breakdown.worlds_bytes)),
        ("disk content", Cell::bytes(breakdown.content_bytes)),
        ("disk backups", Cell::bytes(breakdown.backups_bytes)),
        (
            "disk other",
            Cell::bytes(breakdown.other_bytes(total_bytes)),
        ),
    ]
}

/// The shared `config` grammar for a server/instance: `get`/`set`/`list`,
/// mirroring `hestia config`.
#[derive(Subcommand)]
pub enum ConfigCmd {
    /// Print the value of a setting
    Get {
        /// Setting key (e.g. memory, jvm-args, or a server.properties key)
        key: String,
    },
    /// Set a setting (an empty value clears it)
    Set {
        /// Setting key
        key: String,
        /// New value; a JVM-flag string may start with '-'
        #[arg(allow_hyphen_values = true)]
        value: String,
    },
    /// List every setting
    #[command(visible_alias = "ls")]
    List,
}

/// `<server|instance> <name> config get|set|list`.
pub async fn run_config(client: &Client, target: EntryTarget, cmd: ConfigCmd) -> Result<()> {
    let entry = client.entry();
    match cmd {
        ConfigCmd::Get { key } => match entry.config_get(&target, &key).await? {
            Some(value) => ui::show(View::line(value))?,
            None => bail!("'{key}' is not set"),
        },
        ConfigCmd::Set { key, value } => {
            entry.config_set(&target, &key, &value).await?;
            let next = match target.kind {
                EntryKind::Server => "start",
                EntryKind::Instance => "launch",
            };
            ui::show(View::note(format!("applies from the next {next}")))?;
        }
        ConfigCmd::List => {
            let entries = entry.config_list(&target).await?;
            let defaults = jvm_defaults(client).await;
            show_config_entries(format!("{} config", target.entry), entries, &defaults)?;
        }
    }
    Ok(())
}

/// The launcher-wide JVM defaults (`defaults.memory` / `defaults.jvm-args`), an
/// empty string when unset. An entry that leaves `memory`/`jvm-args` unset
/// inherits these at launch, so `config list` surfaces them.
#[derive(Default)]
struct JvmDefaults {
    memory: String,
    jvm_args: String,
}

/// Fetch the launcher-wide JVM defaults; a failed read yields empty values.
async fn jvm_defaults(client: &Client) -> JvmDefaults {
    async fn read(client: &Client, key: &str) -> String {
        client
            .config()
            .get(key)
            .await
            .ok()
            .flatten()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default()
    }
    JvmDefaults {
        memory: read(client, "defaults.memory").await,
        jvm_args: read(client, "defaults.jvm-args").await,
    }
}

/// Render `config list` entries as a KEY/VALUE table. A `memory`/`jvm-args`
/// entry left unset shows the inherited launcher default (annotated), so the
/// effective launch value is visible.
fn show_config_entries(
    title: impl Into<String>,
    entries: Vec<ConfigEntry>,
    defaults: &JvmDefaults,
) -> Result<()> {
    let rows = entries
        .into_iter()
        .map(|e| {
            let value = if !e.value.is_empty() {
                e.value
            } else {
                match e.key.as_str() {
                    "memory" if !defaults.memory.is_empty() => {
                        format!("{} (default)", defaults.memory)
                    }
                    "jvm-args" if !defaults.jvm_args.is_empty() => {
                        format!("{} (default)", defaults.jvm_args)
                    }
                    _ => e.value,
                }
            };
            vec![e.key, value]
        })
        .collect::<Vec<_>>();
    ui::show(View::table(title, ["KEY", "VALUE"], rows))
}

/// How many content updates the daemon already knows of per entry of `kind`,
/// keyed by entry id. Empty when it cannot say: a list view must not fail over
/// one column.
pub async fn update_counts(client: &Client, kind: EntryKind) -> HashMap<String, usize> {
    match client.content().available_updates(kind).await {
        Ok(entries) => entries
            .into_iter()
            .map(|e| {
                let count = e.updates.iter().filter(|u| u.updatable).count();
                (e.target.entry, count)
            })
            .collect(),
        Err(e) => {
            tracing::debug!(error = %e, "no update counts");
            HashMap::new()
        }
    }
}

pub async fn known_updates(client: &Client) -> Result<Vec<EntryUpdates>, IpcError> {
    let mut known = Vec::new();
    for kind in [EntryKind::Server, EntryKind::Instance] {
        match client.content().available_updates(kind).await {
            Ok(entries) => known.extend(entries),
            Err(error)
                if matches!(
                    client::error_info(&error),
                    ErrorInfo::PluginDisabled { .. } | ErrorInfo::SignInRequired
                ) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(known)
}

pub fn updates_cell(counts: &HashMap<String, usize>, id: &str) -> Cell {
    match counts.get(id).filter(|n| **n > 0) {
        Some(count) => Cell::count(*count),
        None => Cell::absent("-"),
    }
}

/// State of a managed server/instance from its supervised process snapshot
/// (absent means it has never been started). `--json` carries the process's
/// own state token, `stopped` when there is none.
pub fn process_state_cell(process: &Option<ProcessInfo>) -> Cell {
    match process {
        Some(p) if p.state == ProcessState::Running => {
            Cell::token(format!("running (pid {})", p.pid), &p.state)
        }
        Some(p) => Cell::token("stopped", &p.state),
        None => Cell::token("stopped", &"stopped"),
    }
}

/// State for an instance, which may have several concurrent sessions: the count
/// of running ones, or `stopped`. `--json` carries `running` or `stopped`.
pub fn sessions_cell(sessions: &[ProcessInfo]) -> Cell {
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

/// Render backups (newest first) as an ID/KIND/SIZE/AGE table.
pub fn show_backups(title: impl Into<String>, backups: Vec<BackupInfo>) -> Result<()> {
    let rows = backups
        .iter()
        .map(|b| {
            vec![
                b.id.clone().into(),
                Cell::token(b.kind.as_str(), &b.kind),
                Cell::bytes(b.size),
                age_cell(b.created_unix),
            ]
        })
        .collect();
    ui::show(
        View::table(title, ["ID", "KIND", "SIZE", "AGE"], rows)
            .keyed(["id", "kind", "size", "created"]),
    )
}

/// Return the chosen backup: validated when `provided`, otherwise picked from
/// an interactive selector (newest first).
pub fn pick_backup(backups: Vec<BackupInfo>, provided: Option<String>) -> Result<BackupInfo> {
    if backups.is_empty() {
        bail!("no backups yet (see `backup create`)");
    }
    if let Some(reference) = provided {
        return backups
            .into_iter()
            .find(|b| b.id == reference)
            .with_context(|| format!("no backup matches '{reference}'"));
    }
    let labels: Vec<String> = backups
        .iter()
        .map(|b| {
            format!(
                "{} ({}, {}, {})",
                b.id,
                b.kind.as_str(),
                ui::human_bytes(b.size),
                age_label(b.created_unix)
            )
        })
        .collect();
    let index = ui::select("select a backup", &labels)?;
    Ok(backups.into_iter().nth(index).expect("selector index"))
}

/// Interactive fallback for a missing `--force`; errors when stdin is not a
/// terminal so scripts must pass the flag explicitly.
pub fn confirm_restore(name: &str, data: &str, backup: &BackupInfo) -> Result<()> {
    let restore = ui::confirm(
        &format!(
            "restoring '{}' replaces the current {data} of '{name}'",
            backup.id
        ),
        "restore",
        "cancel",
    )
    .context("pass --force to restore without confirming")?;
    if !restore {
        bail!("restore cancelled");
    }
    Ok(())
}

/// The reporter state a backup/restore job opens with, so the gauge reads
/// "backing up…" from the first frame instead of the default "resolving…".
pub fn backup_phase() -> ProvisionProgress {
    ProvisionProgress {
        phase: ProvisionPhase::Backup,
        ..Default::default()
    }
}

/// The restore counterpart: the archive unpacks into staging, nothing is
/// backed up.
pub fn restore_phase() -> ProvisionProgress {
    ProvisionProgress {
        phase: ProvisionPhase::Extract,
        ..Default::default()
    }
}

/// Coarse "how long ago" label for a unix timestamp.
pub fn age_label(created_unix: i64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let secs = now.saturating_sub(created_unix).max(0);
    match secs {
        0..=59 => "just now".to_string(),
        60..=3599 => format!("{}m ago", secs / 60),
        3600..=86_399 => format!("{}h ago", secs / 3600),
        _ => format!("{}d ago", secs / 86_400),
    }
}

pub fn age_cell(unix: i64) -> Cell {
    Cell::time(unix, age_label(unix))
}

/// "how long ago" for an optional stamp; `-` and null when there is none.
pub fn last_played_cell(last_played_unix: Option<i64>) -> Cell {
    last_played_unix.map_or_else(|| Cell::absent("-"), age_cell)
}

pub fn playtime_cell(seconds: i64) -> Cell {
    Cell::seconds(seconds.max(0) as u64, playtime_label(seconds))
}

/// Compact cumulative-duration label, e.g. `3h 20m`, `12m`, `-` when zero.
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

/// The `--edition` flag; java unless asked otherwise.
#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditionArg {
    Java,
    Bedrock,
}

impl From<EditionArg> for Edition {
    fn from(arg: EditionArg) -> Edition {
        match arg {
            EditionArg::Java => Edition::Java,
            EditionArg::Bedrock => Edition::Bedrock,
        }
    }
}

pub async fn fetch_catalogues(client: &Client, kind: EntryKind) -> Result<Vec<EditionCatalogue>> {
    let _spinner = Spinner::start("fetching flavors");
    Ok(client.entry().flavors(kind).await?)
}

pub fn catalogue_for(
    catalogues: Vec<EditionCatalogue>,
    edition: Edition,
) -> Result<EditionCatalogue> {
    catalogues
        .into_iter()
        .find(|catalogue| catalogue.edition == edition)
        .with_context(|| format!("no {} flavors are available", edition_label(edition)))
}

pub async fn fetch_flavors(
    client: &Client,
    kind: EntryKind,
    edition: Edition,
) -> Result<Vec<Flavor>> {
    let catalogue = catalogue_for(fetch_catalogues(client, kind).await?, edition)?;
    Ok(catalogue.flavors)
}

pub fn edition_label(edition: Edition) -> &'static str {
    match edition {
        Edition::Java => "java",
        Edition::Bedrock => "bedrock",
    }
}

pub async fn fetch_versions(
    client: &Client,
    kind: EntryKind,
    edition: Edition,
    flavor: &str,
) -> Result<Vec<GameVersion>> {
    let _spinner = Spinner::start("fetching versions");
    Ok(client.entry().versions(kind, edition, flavor).await?)
}

/// The first item whose id or name the user's reference names.
pub fn find_by_reference<T>(
    items: impl IntoIterator<Item = T>,
    reference: &str,
    id_and_name: impl Fn(&T) -> (&str, &str),
) -> Option<T> {
    items.into_iter().find(|item| {
        let (id, name) = id_and_name(item);
        client::proto::naming::reference_matches(reference, id, name)
    })
}

/// `name (flavor game_version)`, the selector line for a server or instance.
pub fn entry_label(name: &str, flavor: &str, game_version: &str) -> String {
    format!("{name} ({flavor} {game_version})")
}

/// Return the flavor name as given, which the daemon resolves, otherwise picked
/// from an interactive selector.
pub fn pick_flavor(flavors: Vec<Flavor>, provided: Option<String>) -> Result<String> {
    if flavors.is_empty() {
        bail!("no flavors are available");
    }
    if let Some(name) = provided {
        return Ok(name);
    }
    let labels: Vec<String> = flavors.iter().map(flavor_label).collect();
    let details: Vec<String> = flavors.iter().map(flavor_detail).collect();
    let index = ui::select_detailed("select a flavor", &labels, &details)?;
    Ok(flavors[index].id.clone())
}

/// Return the chosen version id: validated against the flavor's catalogue when
/// `provided`, otherwise picked from a searchable picker — releases lead, Tab
/// pulls snapshots and old versions into the pool.
pub fn pick_version(versions: Vec<GameVersion>, provided: Option<String>) -> Result<String> {
    if versions.is_empty() {
        bail!("no versions are available");
    }
    if let Some(id) = provided {
        if versions.iter().any(|v| v.id == id) {
            return Ok(id);
        }
        bail!("unknown version '{id}' (see `hestia server|instance versions`)");
    }
    let items: Vec<ui::PickerItem> = versions
        .iter()
        .map(|v| ui::PickerItem {
            label: v.id.clone(),
            tag: kind_label(v.kind).to_string(),
            stable: v.kind == VersionKind::Release,
        })
        .collect();
    let index = ui::pick("version", items)?;
    Ok(versions[index].id.clone())
}

/// Interactive fallback for a missing `--downgrade`; errors when stdin is not
/// a terminal so scripts must pass the flag explicitly.
pub fn confirm_downgrade(kind: EntryKind, name: &str, from: &str, to: &str) -> Result<()> {
    let (data, safety) = match kind {
        EntryKind::Server => (
            "a world",
            "the current data is backed up automatically first",
        ),
        EntryKind::Instance => (
            "saves",
            "nothing is backed up first (instances have no backups)",
        ),
    };
    let downgrade = ui::confirm(
        &format!(
            "{to} is older than {from}, and Minecraft cannot load {data} \
             written by a newer version; {safety}"
        ),
        &format!("downgrade '{name}'"),
        "cancel",
    )
    .context("pass --downgrade to allow a downgrade")?;
    if !downgrade {
        bail!("downgrade cancelled");
    }
    Ok(())
}

/// The non-interactive form of the selector: the available flavors as a table,
/// with an EDITION column when the daemon offers more than one edition.
/// Every column comes off the wire, so a flavor the daemon ships needs nothing
/// here to describe itself.
fn show_flavors(catalogues: &[EditionCatalogue]) -> Result<()> {
    let (headers, rows) = flavor_table(catalogues);
    if rows.is_empty() {
        return ui::show(View::empty("no flavors are available"));
    }
    ui::show(View::table("flavors", headers, rows))
}

fn flavor_table(catalogues: &[EditionCatalogue]) -> (Vec<&'static str>, Vec<Vec<Cell>>) {
    let grouped = catalogues.len() > 1;
    let names = Names::of(
        catalogues
            .iter()
            .flat_map(|catalogue| catalogue.flavors.iter().map(|f| f.id.clone())),
    );
    let mut headers = vec!["ID", "NAME", "TAKES", "SUMMARY"];
    if grouped {
        headers.insert(0, "EDITION");
    }
    let rows = catalogues
        .iter()
        .flat_map(|catalogue| {
            let names = &names;
            catalogue.flavors.iter().map(move |f| {
                let mut row = vec![
                    names.show(&f.id).into(),
                    f.name.clone().into(),
                    Cell::list(accepts_label(f), &f.accepts),
                    flavor_detail(f).into(),
                ];
                if grouped {
                    row.insert(
                        0,
                        Cell::token(edition_label(catalogue.edition), &catalogue.edition),
                    );
                }
                row
            })
        })
        .collect();
    (headers, rows)
}

/// One selector line: the name and what it takes; the daemon's summary is the
/// row's second line.
pub fn flavor_label(flavor: &Flavor) -> String {
    format!("{} ({})", flavor.name, accepts_label(flavor))
}

/// The summary, prefixed with anything this machine is missing — a flavor that
/// cannot be used yet has to say so before it is picked, not after.
pub fn flavor_detail(flavor: &Flavor) -> String {
    let missing: Vec<String> = flavor
        .requires
        .iter()
        .map(|r| format!("needs {} ({})", r.name, r.url))
        .collect();
    match missing.is_empty() {
        true => flavor.summary.clone(),
        false => format!("{} — {}", missing.join(", "), flavor.summary),
    }
}

fn accepts_label(flavor: &Flavor) -> String {
    flavor
        .accepts
        .iter()
        .map(|kind| kind_plural(*kind))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `<server|instance> versions`: pick a flavor, then list its game versions.
pub async fn list_versions(
    client: &Client,
    kind: EntryKind,
    edition: Edition,
    flavor: Option<String>,
    all: bool,
) -> Result<()> {
    let flavors = fetch_flavors(client, kind, edition).await?;
    let flavor = pick_flavor(flavors, flavor)?;
    let versions = fetch_versions(client, kind, edition, &flavor).await?;
    show_versions(&flavor, versions, all)
}

pub async fn list_flavors(client: &Client, kind: EntryKind) -> Result<()> {
    show_flavors(&fetch_catalogues(client, kind).await?)
}

/// Show a version table, releases only unless `all` includes snapshots and old
/// versions. Long lists page on a terminal and dump plainly when piped.
fn show_versions(flavor: &str, versions: Vec<GameVersion>, all: bool) -> Result<()> {
    let rows: Vec<Vec<Cell>> = versions
        .iter()
        .filter(|v| all || v.kind == VersionKind::Release)
        .map(|v| {
            vec![
                v.id.clone().into(),
                Cell::token(kind_label(v.kind), &v.kind),
            ]
        })
        .collect();
    if rows.is_empty() {
        return ui::show(View::empty("no versions available"));
    }
    ui::show(View::table(
        format!("{flavor} versions"),
        ["VERSION", "TYPE"],
        rows,
    ))
}

pub fn kind_label(kind: VersionKind) -> &'static str {
    match kind {
        VersionKind::Release => "release",
        VersionKind::Snapshot => "snapshot",
        VersionKind::OldBeta => "beta",
        VersionKind::OldAlpha => "alpha",
    }
}

/// The world's game mode, with the flags that change how it plays. `--json`
/// carries the mode's own token, null for a world that could not be read.
pub fn world_mode_cell(world: &WorldInfo) -> Cell {
    if !world.read {
        return Cell::absent("unreadable");
    }
    let mut label = world.game_mode.to_string();
    if world.hardcore {
        label.push_str(" hardcore");
    } else {
        label = format!("{label} ({})", world.difficulty);
    }
    if world.cheats {
        label.push_str(" +cheats");
    }
    Cell::token(label, &world.game_mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue(edition: Edition, ids: &[&str]) -> EditionCatalogue {
        EditionCatalogue {
            edition,
            rules: Vec::new(),
            flavors: ids
                .iter()
                .map(|id| Flavor {
                    id: id.to_string(),
                    ..Default::default()
                })
                .collect(),
            name_key: None,
        }
    }

    #[test]
    fn several_catalogues_group_by_edition() {
        let (headers, rows) = flavor_table(&[
            catalogue(Edition::Java, &["vanilla", "fabric"]),
            catalogue(Edition::Bedrock, &["vanilla"]),
        ]);
        assert_eq!(headers[0], "EDITION");
        let lead: Vec<_> = rows.iter().map(|r| (r[0].text(), r[1].text())).collect();
        assert_eq!(
            lead,
            [
                ("java", "vanilla"),
                ("java", "fabric"),
                ("bedrock", "vanilla")
            ]
        );
    }

    #[test]
    fn a_missing_edition_is_a_clear_error() {
        let err = catalogue_for(vec![catalogue(Edition::Java, &[])], Edition::Bedrock).unwrap_err();
        assert_eq!(err.to_string(), "no bedrock flavors are available");
    }
}
