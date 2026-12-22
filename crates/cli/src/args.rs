use api::pairing::JoinToken;
use api::protocol::Endpoint;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "hestia", version, about = "Hestia command line client")]
pub struct Cli {
    #[arg(short = 'c', long, global = true, env = "HESTIA_CONTEXT")]
    pub context: Option<String>,
    #[arg(
        short = 'H',
        long,
        global = true,
        env = "HESTIA_HOST",
        value_name = "ENDPOINT"
    )]
    pub host: Option<Endpoint>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(about = "Show client and daemon versions")]
    Version,
    #[command(about = "Create a one-time join token for a remote client")]
    Pair,
    #[command(subcommand, about = "Manage the daemons this client connects to")]
    Context(ContextCommand),
    #[command(
        subcommand,
        about = "Manage the remote clients paired with this daemon"
    )]
    Client(ClientCommand),
    #[command(subcommand, about = "Manage the Minecraft servers this daemon hosts")]
    Server(ServerCommand),
    #[command(subcommand, about = "Run the hestiad daemon on this computer")]
    Daemon(DaemonCommand),
}

#[derive(Debug, Subcommand)]
pub enum ServerCommand {
    #[command(about = "Create a server")]
    Create {
        name: String,
        #[arg(long, default_value = "vanilla")]
        software: String,
        #[arg(long, value_name = "VERSION")]
        game_version: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum DaemonCommand {
    #[command(about = "Start the daemon")]
    Start,
    #[command(about = "Stop the daemon")]
    Stop,
    #[command(about = "Show or set whether the daemon starts at login")]
    Autostart { state: Option<Switch> },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Switch {
    On,
    Off,
}

#[derive(Debug, Subcommand)]
pub enum ContextCommand {
    #[command(alias = "list", about = "List contexts")]
    Ls,
    #[command(about = "Add a context; tcp endpoints are paired with --token")]
    Add {
        name: String,
        endpoint: Endpoint,
        #[arg(long)]
        token: Option<JoinToken>,
        #[arg(
            long,
            value_name = "NAME",
            help = "Name the daemon lists this client under [default: hostname]"
        )]
        client_name: Option<String>,
    },
    #[command(about = "Set the current context")]
    Use { name: String },
    #[command(alias = "remove", about = "Remove a context")]
    Rm { name: String },
}

#[derive(Debug, Subcommand)]
pub enum ClientCommand {
    #[command(alias = "list", about = "List paired clients")]
    Ls,
    #[command(alias = "revoke", about = "Revoke a paired client")]
    Rm { id: String },
}
