mod client;
mod content;
mod context;
mod daemon;
mod pair;
mod server;
mod stats;
mod system;
mod version;

use ::client::ClientError;
use clap::Subcommand;

use self::client::ClientCommand;
use self::content::ContentCommand;
use self::context::ContextCommand;
use self::daemon::DaemonCommand;
use self::server::ServerCommand;
use self::stats::StatsArgs;
use self::system::SystemCommand;
use crate::app::App;

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(subcommand, about = "Manage the Minecraft servers a daemon hosts")]
    Server(ServerCommand),
    #[command(about = "Show the live resource usage of a daemon's computer and servers")]
    Stats(StatsArgs),
    #[command(subcommand, about = "Show what a daemon stores")]
    System(SystemCommand),
    #[command(subcommand, about = "Manage where a daemon gets content from")]
    Content(ContentCommand),
    #[command(subcommand, about = "Run the hestiad daemon on this computer")]
    Daemon(DaemonCommand),
    #[command(subcommand, about = "Manage the daemons this client connects to")]
    Context(ContextCommand),
    #[command(subcommand, about = "Manage the remote clients paired with a daemon")]
    Client(ClientCommand),
    #[command(about = "Create a one-time join token for a remote client")]
    Pair,
    #[command(about = "Show client and daemon versions")]
    Version,
}

impl Command {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Server(command) => command.run(app).await,
            Self::Stats(args) => stats::run(app, args).await,
            Self::System(command) => command.run(app).await,
            Self::Content(command) => command.run(app).await,
            Self::Daemon(command) => command.run(app).await,
            Self::Context(command) => command.run(app).await,
            Self::Client(command) => command.run(app).await,
            Self::Pair => pair::run(app).await,
            Self::Version => version::run(app).await,
        }
    }

    pub fn uses_target(&self) -> bool {
        !matches!(self, Self::Daemon(_) | Self::Context(_))
    }
}
