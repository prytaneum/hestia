mod add;
mod categories;
mod install;
mod ls;
mod scope;
mod search;
mod show;
mod update;
mod versions;

use api::content::{
    ContentFile, ContentKind, ContentToggle, ContentTracking, ListContent, RemoveContent,
    ToggleContent, TrackContent,
};
use clap::{Subcommand, ValueEnum};
use client::{Client, ClientError};

use self::add::Add;
use self::categories::Categories;
use self::search::Search;
use self::show::Show;
use self::update::Update;
use self::versions::Versions;
use crate::app::App;
use crate::ui::{Confirm, usage_error};

const DISABLED: &str = ".disabled";

#[derive(Debug, Subcommand)]
pub enum ContentCommand {
    #[command(visible_alias = "list", about = "List a server's content")]
    Ls {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Search for content that fits a server")]
    Search(Search),
    #[command(about = "List the categories a search can be narrowed to")]
    Categories(Categories),
    #[command(visible_alias = "inspect", about = "Show the details of a project")]
    Show(Show),
    #[command(about = "List a project's versions that fit a server")]
    Versions(Versions),
    #[command(about = "Add a project or a local file to a stopped server")]
    Add(Add),
    #[command(about = "Update a stopped server's content")]
    Update(Update),
    #[command(about = "Enable content that was disabled")]
    Enable {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Name or file name of the content")]
        content: String,
    },
    #[command(about = "Disable content without removing it")]
    Disable {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Name or file name of the content")]
        content: String,
    },
    #[command(
        about = "Choose the provider some content updates from",
        after_help = "Example:\n  hestia server content track survival worldedit --provider curseforge"
    )]
    Track {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Name or file name of the content")]
        content: String,
        #[arg(
            long,
            help = "Provider that has the same file, see `hestia content providers`"
        )]
        provider: String,
    },
    #[command(visible_alias = "remove", about = "Remove content from a server")]
    Rm {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Name or file name of the content")]
        content: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Kind {
    Plugin,
    Mod,
    Datapack,
}

impl ContentCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Ls { server } => ls::run(app, server).await,
            Self::Search(args) => search::run(app, args).await,
            Self::Categories(args) => categories::run(app, args).await,
            Self::Show(args) => show::run(app, args).await,
            Self::Versions(args) => versions::run(app, args).await,
            Self::Add(args) => add::run(app, args).await,
            Self::Update(args) => update::run(app, args).await,
            Self::Enable { server, content } => toggle(app, server, &content, true).await,
            Self::Disable { server, content } => toggle(app, server, &content, false).await,
            Self::Track {
                server,
                content,
                provider,
            } => track(app, server, &content, provider).await,
            Self::Rm {
                server,
                content,
                confirm,
            } => {
                let client = app.client()?;
                let found = find(&client, &server, &content).await?;
                confirm.ask(format_args!(
                    "Remove {} ({}) from {server}?",
                    found.name, found.file_name
                ));
                let route = RemoveContent {
                    server,
                    file: found.file_name,
                };
                client.send(&route, &()).await?;
                app.output.note(format_args!("Removed {}", found.name));
                Ok(())
            }
        }
    }
}

impl From<Kind> for ContentKind {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Plugin => Self::Plugin,
            Kind::Mod => Self::Mod,
            Kind::Datapack => Self::DataPack,
        }
    }
}

async fn toggle(
    app: &App,
    server: String,
    content: &str,
    enabled: bool,
) -> Result<(), ClientError> {
    let client = app.client()?;
    let found = find(&client, &server, content).await?;
    let route = ToggleContent {
        server,
        file: found.file_name,
    };
    client.send(&route, &ContentToggle { enabled }).await?;
    app.output.note(format_args!(
        "{} {}",
        if enabled { "Enabled" } else { "Disabled" },
        found.name
    ));
    Ok(())
}

async fn track(
    app: &App,
    server: String,
    content: &str,
    provider: String,
) -> Result<(), ClientError> {
    let client = app.client()?;
    let found = find(&client, &server, content).await?;
    let route = TrackContent {
        server,
        file: found.file_name,
    };
    let tracking = ContentTracking { provider };
    client.send(&route, &tracking).await?;
    app.output.note(format_args!(
        "{} now updates from {}",
        found.name, tracking.provider
    ));
    Ok(())
}

async fn find(client: &Client, server: &str, content: &str) -> Result<ContentFile, ClientError> {
    let route = ListContent {
        server: server.to_owned(),
        kind: None,
    };
    let files = client.send(&route, &()).await?;
    pick(files, server, content)
}

fn pick(
    mut files: Vec<ContentFile>,
    server: &str,
    content: &str,
) -> Result<ContentFile, ClientError> {
    if let Some(index) = files.iter().position(|file| file.file_name == content) {
        return Ok(files.swap_remove(index));
    }
    files.retain(|file| matches(file, content));
    let Some(found) = files.pop() else {
        usage_error(format_args!("{server} has no content named {content:?}"));
    };
    if let Some(other) = files.pop() {
        usage_error(format_args!(
            "{content:?} is both {} and {}, use the file name",
            found.file_name, other.file_name
        ));
    }
    Ok(found)
}

fn matches(file: &ContentFile, content: &str) -> bool {
    let base = file.file_name.strip_suffix(DISABLED);
    let base = base.unwrap_or(&file.file_name);
    base.eq_ignore_ascii_case(content)
        || file.name.to_lowercase() == content.to_lowercase()
        || file
            .source
            .as_ref()
            .is_some_and(|source| source.project_id == content)
}

fn label(kind: ContentKind) -> &'static str {
    match kind {
        ContentKind::Mod => "mod",
        ContentKind::Plugin => "plugin",
        ContentKind::ResourcePack => "resourcepack",
        ContentKind::ShaderPack => "shaderpack",
        ContentKind::DataPack => "datapack",
        ContentKind::World => "world",
        ContentKind::Modpack => "modpack",
    }
}
