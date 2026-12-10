//! `hestia plugin …`.

mod approval;
mod author;
mod manage;

use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand)]
pub enum PluginCmd {
    #[command(flatten)]
    Author(author::AuthorCmd),
    #[command(flatten)]
    Manage(manage::ManageCmd),
}

pub async fn run(cmd: PluginCmd) -> Result<()> {
    match cmd {
        PluginCmd::Author(cmd) => author::run(cmd).await,
        PluginCmd::Manage(cmd) => manage::run(cmd).await,
    }
}
