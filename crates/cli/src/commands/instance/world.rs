//! The instance's save worlds: listing them and launching straight into one.

use anyhow::{bail, Result};
use clap::Subcommand;
use client::proto::instance::QuickPlay;
use client::Client;

use super::LaunchFlags;
use crate::support::cells::{last_played_cell, world_mode_cell};
use crate::ui::{self, Cell, View};

#[derive(Subcommand)]
pub enum WorldCmd {
    /// Launch the instance straight into a save world (needs Minecraft 1.20+)
    Play {
        /// World folder under `data/saves/` (prompts when omitted)
        world: Option<String>,
        #[command(flatten)]
        flags: LaunchFlags,
    },
}

pub(super) async fn run(client: &Client, instance: &str, cmd: WorldCmd) -> Result<()> {
    match cmd {
        WorldCmd::Play { world, flags } => {
            let folder = match world {
                Some(folder) => folder,
                None => pick(client, instance).await?,
            };
            flags
                .launch(client, instance, Some(QuickPlay::World(folder)))
                .await
        }
    }
}

pub(super) async fn list(client: &Client, instance: &str) -> Result<()> {
    let worlds = client.instance().worlds(instance).await?;
    if worlds.is_empty() {
        return ui::show(View::empty("no worlds yet — create one in-game first"));
    }
    let rows = worlds
        .iter()
        .map(|world| {
            vec![
                world.name.clone().into(),
                world.folder.clone().into(),
                world.version.clone().into(),
                world_mode_cell(world),
                last_played_cell(world.last_played_unix),
                Cell::bytes(world.size_bytes),
            ]
        })
        .collect();
    ui::show(View::table(
        "Worlds",
        ["NAME", "FOLDER", "VERSION", "MODE", "PLAYED", "SIZE"],
        rows,
    ))
}

async fn pick(client: &Client, instance: &str) -> Result<String> {
    let worlds = client.instance().worlds(instance).await?;
    if worlds.is_empty() {
        bail!("'{instance}' has no worlds yet — create one in-game first");
    }
    let labels: Vec<String> = worlds
        .iter()
        .map(|w| format!("{} ({})", w.name, w.folder))
        .collect();
    let index = ui::select("which world?", &labels)?;
    Ok(worlds
        .into_iter()
        .nth(index)
        .expect("selector index")
        .folder)
}
