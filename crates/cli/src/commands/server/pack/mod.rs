mod create;
mod install;
mod update;

use std::path::Path;

use api::packs::{GetPack, Pack, PackRequest, UnlinkPack};
use api::servers::GetServer;
use clap::{Args, Subcommand};
use client::{Client, ClientError};

use self::create::Create;
use self::install::Install;
use self::update::Update;
use super::content::DEFAULT_PROVIDER;
use super::{backup, is_over};
use crate::app::App;
use crate::ui::usage_error;

const PACK_EXTENSIONS: [&str; 2] = ["mrpack", "zip"];

#[derive(Debug, Subcommand)]
pub enum PackCommand {
    #[command(about = "Create a server from a modpack, install it and print its id")]
    Create(Create),
    #[command(visible_alias = "inspect", about = "Show the modpack a server runs")]
    Show {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(
        about = "Install a modpack, with the software and versions it needs, on a stopped server"
    )]
    Install(Install),
    #[command(about = "Update a stopped server's modpack to its newest version")]
    Update(Update),
    #[command(about = "Forget a server's modpack, keeping its files")]
    Unlink {
        #[arg(help = "Server name or id")]
        server: String,
    },
}

#[derive(Debug, Args)]
pub struct Source {
    #[arg(help = "Project slug or id, or the path of a local .mrpack or .zip file")]
    pack: String,
    #[arg(
        long,
        value_name = "VERSION",
        help = "Version of the modpack [default: the newest one]"
    )]
    version: Option<String>,
    #[arg(
        long,
        help = "Where the project is: modrinth or curseforge [default: modrinth]"
    )]
    provider: Option<String>,
}

impl Source {
    fn file(&self) -> Option<&Path> {
        let path = Path::new(&self.pack);
        let local = path.extension().is_some_and(|extension| {
            PACK_EXTENSIONS
                .iter()
                .any(|local| extension.eq_ignore_ascii_case(local))
        });
        if local && (self.version.is_some() || self.provider.is_some()) {
            usage_error("--version and --provider only apply to projects");
        }
        local.then_some(path)
    }

    fn request(self) -> PackRequest {
        PackRequest {
            provider: self.provider.unwrap_or_else(|| DEFAULT_PROVIDER.to_owned()),
            project_id: self.pack,
            version_id: self.version,
        }
    }
}

impl PackCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Create(args) => create::run(app, args).await,
            Self::Show { server } => {
                let pack = app.client()?.send(&GetPack { server }, &()).await?;
                app.output.show(&pack, |pack| {
                    pack.as_ref()
                        .map_or_else(|| "No modpack".to_owned(), describe)
                })
            }
            Self::Install(args) => install::run(app, args).await,
            Self::Update(args) => update::run(app, args).await,
            Self::Unlink { server } => {
                let note = format!("Unlinked the modpack of {server}");
                app.client()?.send(&UnlinkPack { server }, &()).await?;
                app.output.note(note);
                Ok(())
            }
        }
    }
}

async fn back_up(app: &App, client: &Client, server: &str) -> Result<(), ClientError> {
    let route = GetServer {
        server: server.to_owned(),
    };
    let server = client.send(&route, &()).await?;
    if !is_over(&server.status) {
        usage_error(format_args!(
            "{} is running, stop it with `hestia server stop {}`",
            server.name, server.id
        ));
    }
    let backup = backup::create(app, client, server.id.to_string()).await?;
    app.output.note(format_args!("Backed up as {}", backup.id));
    Ok(())
}

fn describe(pack: &Pack) -> String {
    let mut lines = vec![
        format!("Name:    {}", pack.name),
        format!("Version: {}", pack.version),
        format!(
            "Source:  {}",
            pack.link.as_ref().map_or("local file", |link| &link.url)
        ),
    ];
    if !pack.blocked.is_empty() {
        lines.push("Download these by hand and add them to the server:".to_owned());
        lines.extend(
            pack.blocked
                .iter()
                .map(|file| format!("  {} {}", file.name, file.url)),
        );
    }
    lines.join("\n")
}
