use std::path::Path;

use api::packs::{GetPack, GetPackUpdate, InstallPack, Pack, PackRequest, UnlinkPack, UploadPack};
use clap::{Args, Subcommand};
use client::{Client, ClientError};

use super::content::DEFAULT_PROVIDER;
use super::start::preparing;
use super::transfer::upload;
use crate::app::App;
use crate::ui::usage_error;

const PACK_EXTENSIONS: [&str; 2] = ["mrpack", "zip"];

#[derive(Debug, Subcommand)]
pub enum PackCommand {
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
    Update {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Forget a server's modpack, keeping its files")]
    Unlink {
        #[arg(help = "Server name or id")]
        server: String,
    },
}

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server pack install modded cobblemon-fabric\n  \
                  hestia server pack install modded ./my-pack.mrpack"
)]
pub struct Install {
    #[arg(help = "Server name or id")]
    server: String,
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

impl PackCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let client = app.client()?;
        match self {
            Self::Show { server } => {
                let pack = client.send(&GetPack { server }, &()).await?;
                app.output.show(&pack, |pack| {
                    pack.as_ref()
                        .map_or_else(|| "No modpack".to_owned(), describe)
                })
            }
            Self::Install(args) => install(app, &client, args).await,
            Self::Update { server } => update(app, &client, server).await,
            Self::Unlink { server } => {
                let note = format!("Unlinked the modpack of {server}");
                client.send(&UnlinkPack { server }, &()).await?;
                app.output.note(note);
                Ok(())
            }
        }
    }
}

async fn install(app: &App, client: &Client, args: Install) -> Result<(), ClientError> {
    let Install {
        server,
        pack,
        version,
        provider,
    } = args;
    if is_local(&pack) {
        if version.is_some() || provider.is_some() {
            usage_error("--version and --provider only apply to projects");
        }
        let name = server.clone();
        let sent = upload(app, client, Path::new(&pack), |file| UploadPack {
            server: name,
            name: file,
        });
        return preparing(app, client, &server, sent).await;
    }
    let request = PackRequest {
        provider: provider.unwrap_or_else(|| DEFAULT_PROVIDER.to_owned()),
        project_id: pack,
        version_id: version,
    };
    let route = InstallPack {
        server: server.clone(),
    };
    preparing(app, client, &server, client.send(&route, &request)).await
}

async fn update(app: &App, client: &Client, server: String) -> Result<(), ClientError> {
    let route = GetPack {
        server: server.clone(),
    };
    let Some(pack) = client.send(&route, &()).await? else {
        usage_error(format_args!("{server} has no modpack"));
    };
    let Some(link) = pack.link else {
        usage_error(format_args!(
            "{} was installed from a file, install its new version with `hestia server pack install`",
            pack.name
        ));
    };
    let route = GetPackUpdate {
        server: server.clone(),
    };
    let Some(update) = client.send(&route, &()).await? else {
        app.output
            .note(format_args!("{} {} is up to date", pack.name, pack.version));
        return Ok(());
    };
    app.output.note(format_args!(
        "Updating {} from {} to {}",
        pack.name, pack.version, update.version
    ));
    let request = PackRequest {
        provider: link.provider,
        project_id: link.project_id,
        version_id: Some(update.version_id),
    };
    let route = InstallPack {
        server: server.clone(),
    };
    preparing(app, client, &server, client.send(&route, &request)).await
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

fn is_local(pack: &str) -> bool {
    Path::new(pack).extension().is_some_and(|extension| {
        PACK_EXTENSIONS
            .iter()
            .any(|local| extension.eq_ignore_ascii_case(local))
    })
}
