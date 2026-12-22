use api::system::{DiskUsage, GetDiskUsage};
use clap::Subcommand;
use client::ClientError;

use crate::app::App;
use crate::ui::{Table, bytes};

#[derive(Debug, Subcommand)]
pub enum SystemCommand {
    #[command(about = "Show how much disk space a daemon's servers and downloads use")]
    Df {
        #[arg(short, long, help = "Show the size of each server")]
        verbose: bool,
    },
}

impl SystemCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let Self::Df { verbose } = self;
        let client = app.client()?;
        let progress = app.output.progress();
        progress.stage("Measuring");
        let usage = client.send(&GetDiskUsage {}, &()).await?;
        drop(progress);
        app.output.show(&usage, |usage| {
            if verbose {
                format!("{}\n\n{}", summary(usage), servers(usage))
            } else {
                summary(usage).to_string()
            }
        })
    }
}

fn summary(usage: &DiskUsage) -> Table<3> {
    let sizes = usage.servers.iter().map(|server| server.size);
    let row = |kind: &str, total: String, size| [kind.to_owned(), total, bytes(size)];
    Table::new(
        ["TYPE", "TOTAL", "SIZE"],
        [
            row("Servers", usage.servers.len().to_string(), sizes.sum()),
            row("Game files", "-".to_owned(), usage.game_files),
            row("Java", "-".to_owned(), usage.java),
            row("Cache", "-".to_owned(), usage.cache),
        ],
    )
}

fn servers(usage: &DiskUsage) -> Table<3> {
    Table::new(
        ["NAME", "SIZE", "ID"],
        usage.servers.iter().map(|server| {
            [
                server.name.clone(),
                bytes(server.size),
                server.id.to_string(),
            ]
        }),
    )
}
