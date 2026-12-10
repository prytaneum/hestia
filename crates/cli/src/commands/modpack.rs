//! `hestia modpack …` (browse and install), and the entry-first
//! `<server|instance> <name> modpack …` for the pack an entry runs.

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use client::proto::content::{
    ContentFailure, ContentKind, InstalledModpack, ModpackDone, ModpackMove, ModpackRef,
    ModpackTarget, PackPolicy, SearchQuery, SearchSort,
};
use client::proto::error::{EntryKind, EntryTarget};
use client::Client;

use super::content::{self, BrowseCmd};
use crate::support::args::is_url;
use crate::support::catalogue::confirm_downgrade;
use crate::support::daemon::connect;
use crate::support::entry::find_by_reference;
use crate::support::eula;
use crate::ui::{self, Cell, PickerItem, ProvisionReporter, Spinner, View};

/// `hestia modpack <search|info|versions|install>`. The first three are the
/// shared browse grammar every content kind has; `install` is the modpack-only
/// verb, since a pack is the one kind that produces an entry rather than going
/// into one.
#[derive(Subcommand)]
pub enum ModpackCmd {
    /// Install a modpack into a new (or, with --into, an existing) entry
    Install(InstallArgs),
    #[command(flatten)]
    Browse(BrowseCmd),
}

#[derive(clap::Args, Default)]
pub struct InstallArgs {
    /// Project slug or id, a source's page URL, or a path to a pack file
    /// (searches interactively when omitted)
    pub pack: Option<String>,
    #[arg(short = 'V', long, help = "Pin a pack version (id or number)")]
    pub version: Option<String>,
    #[arg(
        long,
        conflicts_with = "into",
        help = "Build a server from the pack instead of an instance"
    )]
    pub server: bool,
    #[arg(
        long,
        help = "Install into an existing server or instance instead of creating one"
    )]
    pub into: Option<String>,
    #[arg(long, help = "Name the new entry (defaults to the pack's own name)")]
    pub name: Option<String>,
    #[arg(
        short = 'S',
        long,
        help = "Content source to resolve the pack on (default: the first configured one)"
    )]
    pub source: Option<String>,
    #[arg(long, help = "Accept the Minecraft EULA (creating a server)")]
    pub eula: bool,
    #[arg(long, help = "Pin the new server's game port")]
    pub port: Option<u16>,
}

/// The per-entry actions, reached as `hestia <server|instance> <name> modpack …`.
#[derive(Subcommand)]
pub enum EntryModpackCmd {
    /// The modpack this entry runs
    Status,
    /// Move the pack to another published version, or to a pack file
    Update {
        /// Pack version to move to (id or number; newest when omitted), or a
        /// path to a pack file — the only way a pack no source published updates
        version: Option<String>,
        #[arg(
            long,
            help = "Allow moving to a pack built for an older game version (saves do not downgrade)"
        )]
        downgrade: bool,
        #[arg(
            long,
            help = "Accept a pack file holding another pack than the entry runs"
        )]
        other_pack: bool,
        #[arg(
            long,
            conflicts_with_all = ["version", "downgrade", "other_pack"],
            help = "Only report whether a newer pack version exists, without applying"
        )]
        check: bool,
    },
    /// Take the pack out, keeping its content or removing it (asks when neither flag is given)
    #[command(visible_alias = "rm")]
    Remove {
        #[arg(
            long,
            conflicts_with = "all",
            help = "Keep everything the pack installed as your own content"
        )]
        keep: bool,
        #[arg(
            long,
            help = "Remove the pack's content too, except files you have edited"
        )]
        all: bool,
    },
}

pub async fn run(cmd: ModpackCmd) -> Result<()> {
    match cmd {
        ModpackCmd::Install(args) => {
            let client = connect().await?;
            install(&client, args).await
        }
        ModpackCmd::Browse(cmd) => content::run_browse(ContentKind::Modpack, cmd).await,
    }
}

pub async fn install(client: &Client, args: InstallArgs) -> Result<()> {
    let pack = pack_ref(client, &args).await?;
    let target = match &args.into {
        Some(entry) => ModpackTarget::Existing {
            entry: entry.clone(),
        },
        None => ModpackTarget::Create {
            name: args.name.clone().unwrap_or_default(),
        },
    };
    let to_server =
        args.server || matches!(&args.into, Some(entry) if is_server(client, entry).await?);

    let done = if to_server {
        let eula = args.eula || confirm_eula(&args)?;
        ProvisionReporter::run(None, async |on_progress| {
            client
                .modpack()
                .install_server(pack, target, eula, args.port, on_progress)
                .await
        })
        .await
    } else {
        ProvisionReporter::run(None, async |on_progress| {
            client
                .modpack()
                .install_instance(pack, target, on_progress)
                .await
        })
        .await
    };
    report(done?, to_server)
}

pub async fn run_entry(kind: EntryKind, name: String, cmd: EntryModpackCmd) -> Result<()> {
    let client = connect().await?;
    let entry = EntryTarget::new(kind, name);
    match cmd {
        EntryModpackCmd::Status => status(&client, &entry).await,
        EntryModpackCmd::Update { check: true, .. } => check_update(&client, &entry).await,
        EntryModpackCmd::Update {
            version,
            downgrade,
            other_pack,
            ..
        } => {
            let to = ModpackMove {
                allow_downgrade: downgrade,
                allow_other_pack: other_pack,
                ..ModpackMove::default()
            };
            let to = match version.as_deref().and_then(pack_file) {
                Some(path) => confirm_file_update(&client, &entry, path?, to).await?,
                None => ModpackMove {
                    version: version.unwrap_or_default(),
                    ..to
                },
            };
            update(&client, &entry, to).await
        }
        EntryModpackCmd::Remove { keep, all } => {
            let keep_content = keep || (!all && ask_keep_content(&entry.entry)?);
            remove(&client, &entry, keep_content).await
        }
    }
}

async fn status(client: &Client, entry: &EntryTarget) -> Result<()> {
    let name = &entry.entry;
    let Some(pack) = client.modpack().status(entry).await? else {
        return ui::show(View::note(format!("'{name}' was not built from a modpack")));
    };
    show_pack(&pack)
}

async fn check_update(client: &Client, entry: &EntryTarget) -> Result<()> {
    let name = &entry.entry;
    let update = client.modpack().check_update(entry, "").await?;
    let Some(update) = update else {
        return ui::show(View::note(format!(
            "'{name}' runs no pack that can be checked"
        )));
    };
    let fitting = update
        .fitting
        .filter(|fit| fit.version_id != update.latest_version_id);
    if !update.updatable && fitting.is_none() {
        return ui::show(View::note(format!(
            "'{name}' is on the newest pack version ({})",
            update.latest_version_number
        )));
    }
    let mut rows = vec![
        ("current".to_string(), update.current_version_number),
        ("latest".to_string(), update.latest_version_number),
    ];
    if let Some(fit) = fitting {
        rows.push((format!("for {}", fit.game_version), fit.version_number));
    }
    ui::show(View::detail(rows))
}

/// What `--keep-pack` asks of a version change: the pack stays where it is.
pub fn pack_policy(keep_pack: bool) -> PackPolicy {
    match keep_pack {
        true => PackPolicy::Keep,
        false => PackPolicy::Move,
    }
}

/// Pack content a version change could not install.
pub(super) fn show_failures(failures: &[ContentFailure]) -> Result<()> {
    for failure in failures {
        ui::show(View::note(format!(
            "could not install {}: {}",
            failure.item, failure.error
        )))?;
    }
    Ok(())
}

/// Ask before a pack file does what the flags did not allow: replace the pack,
/// or take the entry back a game version.
async fn confirm_file_update(
    client: &Client,
    entry: &EntryTarget,
    path: String,
    to: ModpackMove,
) -> Result<ModpackMove> {
    let name = &entry.entry;
    let modpack = client.modpack();
    let pack = modpack.status(entry).await?;
    let preview = modpack.preview_update(entry, &path).await?;
    let pack = pack.with_context(|| format!("'{name}' was not built from a modpack"))?;
    if !preview.same_pack && !to.allow_other_pack {
        let replace = ui::confirm(
            &format!(
                "that file is the pack '{}', not '{}' which '{name}' runs",
                preview.name, pack.name
            ),
            "replace the pack",
            "cancel",
        )
        .context("pass --other-pack to replace the pack with another one")?;
        if !replace {
            bail!("update cancelled");
        }
    }
    if preview.downgrade && !to.allow_downgrade {
        confirm_downgrade(entry.kind, name, &pack.game_version, &preview.game_version)?;
    }
    Ok(ModpackMove {
        path,
        allow_downgrade: true,
        allow_other_pack: true,
        ..to
    })
}

/// The absolute path, when the argument names a file on disk.
fn pack_file(given: &str) -> Option<Result<String>> {
    std::path::Path::new(given).is_file().then(|| {
        Ok(std::fs::canonicalize(given)
            .with_context(|| format!("cannot resolve {given}"))?
            .to_string_lossy()
            .into_owned())
    })
}

async fn update(client: &Client, entry: &EntryTarget, to: ModpackMove) -> Result<()> {
    let done = ProvisionReporter::run(None, async |on_progress| {
        client.modpack().update(entry, to, on_progress).await
    })
    .await?;
    report(done, entry.kind == EntryKind::Server)
}

/// Interactive fallback for a `remove` given neither `--keep` nor `--all`;
/// errors when stdin is not a terminal so scripts must say which they mean.
fn ask_keep_content(name: &str) -> Result<bool> {
    let picked = ui::select_detailed(
        &format!("Remove the modpack from '{name}'"),
        &["Keep its content".to_string(), "Remove it all".to_string()],
        &[
            "the pack is forgotten; its mods and files stay as your own".to_string(),
            "its mods and files are deleted, except files you have edited".to_string(),
        ],
    )
    .context("pass --keep to keep the pack's content or --all to remove it")?;
    Ok(picked == 0)
}

async fn remove(client: &Client, entry: &EntryTarget, keep_content: bool) -> Result<()> {
    let name = &entry.entry;
    let result = client.modpack().remove(entry, keep_content).await?;
    if keep_content {
        return ui::show(View::line(format!(
            "removed the pack from '{name}'; {} file(s) stay as your own content",
            result.released_files
        )));
    }
    ui::show(View::line(format!(
        "removed {} file(s) and {} game-directory file(s) from '{name}'",
        result.removed_files, result.removed_overrides
    )))?;
    if !result.kept.is_empty() {
        ui::show(View::note(format!(
            "kept {} file(s) you had edited: {}",
            result.kept.len(),
            result.kept.join(", ")
        )))?;
    }
    Ok(())
}

/// A URL, else an existing path as a pack file, else a project on the source.
async fn pack_ref(client: &Client, args: &InstallArgs) -> Result<ModpackRef> {
    let source = args.source.clone().unwrap_or_default();
    let version = args.version.clone().unwrap_or_default();
    let Some(given) = args.pack.clone() else {
        let project = search_for_pack(client, &source).await?;
        return Ok(ModpackRef {
            source,
            project,
            version,
            ..ModpackRef::default()
        });
    };
    if is_url(&given) {
        return Ok(ModpackRef {
            source,
            url: given,
            version,
            ..ModpackRef::default()
        });
    }
    if let Some(path) = pack_file(&given) {
        return Ok(ModpackRef {
            path: path?,
            ..ModpackRef::default()
        });
    }
    Ok(ModpackRef {
        source,
        project: given,
        version,
        ..ModpackRef::default()
    })
}

async fn search_for_pack(client: &Client, source: &str) -> Result<String> {
    if !ui::interactive_output() {
        bail!("name a modpack to install (a slug, a URL, or a pack file path)");
    }
    let query = ui::input("search modpacks", "")?;
    let hits = {
        let _spinner = Spinner::start("searching");
        client
            .content()
            .search(&SearchQuery {
                source: source.to_string(),
                kind: ContentKind::Modpack,
                query,
                sort: SearchSort::Downloads,
                limit: 50,
                ..SearchQuery::default()
            })
            .await?
            .hits
    };
    if hits.is_empty() {
        bail!("no modpacks matched");
    }
    let items = hits
        .iter()
        .map(|h| PickerItem {
            label: h.title.clone(),
            tag: format!(
                "{} · {}",
                content::format::compact(h.downloads),
                h.description
            ),
            stable: true,
        })
        .collect();
    let picked = ui::pick("modpack", items)?;
    Ok(hits[picked].id.clone())
}

/// Piped, this refuses, so a script cannot accept the EULA by accident.
fn confirm_eula(args: &InstallArgs) -> Result<bool> {
    if args.into.is_some() {
        return Ok(false);
    }
    ui::confirm(
        &format!("Do you accept the Minecraft EULA ({})?", eula::URL),
        "accept",
        "cancel",
    )
    .context("creating a server requires accepting the EULA (pass --eula)")
}

async fn is_server(client: &Client, reference: &str) -> Result<bool> {
    let servers = client.server().list().await?;
    Ok(find_by_reference(servers, reference, |s| (&s.id, &s.name)).is_some())
}

fn report(done: ModpackDone, to_server: bool) -> Result<()> {
    let noun = if to_server { "server" } else { "instance" };
    ui::show(View::line(format!(
        "'{}' installed into {noun} '{}'",
        done.pack.name, done.entry_name
    )))?;
    show_pack(&done.pack)?;
    show_failures(&done.failures)?;
    ui::show_warnings(&done.warnings)
}

fn show_pack(pack: &InstalledModpack) -> Result<()> {
    let loader = match pack.loader.is_empty() {
        true => "vanilla".to_string(),
        false => match pack.loader_version.is_empty() {
            true => pack.loader.clone(),
            false => format!("{} {}", pack.loader, pack.loader_version),
        },
    };
    ui::show(View::detail([
        ("modpack", Cell::from(pack.name.clone())),
        ("version", pack.version_number.clone().into()),
        ("game", pack.game_version.clone().into()),
        ("loader", loader.into()),
        ("source", pack.source.clone().into()),
        ("content", Cell::count(pack.files.len() as u64)),
        ("pack files", Cell::count(pack.overrides.len() as u64)),
    ]))
}
