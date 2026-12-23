use api::players::{
    ChangePlayer, ListPlayers, Player, PlayerChange, UpdateWhitelist, WhitelistUpdate,
};
use clap::{Args, Subcommand};
use client::ClientError;

use crate::app::App;
use crate::ui::{Confirm, Table, date};

#[derive(Debug, Args)]
pub struct Target {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(help = "Name of the player")]
    player: String,
}

#[derive(Debug, Subcommand)]
pub enum PlayerCommand {
    #[command(visible_alias = "list", about = "List a server's players")]
    Ls {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(long, help = "Only those who are on the server")]
        online: bool,
    },
    #[command(about = "Make a player an operator, who can run every command")]
    Op(Target),
    #[command(about = "Remove a player from the operators")]
    Deop(Target),
    #[command(about = "Add a player to the whitelist")]
    Allow(Target),
    #[command(about = "Remove a player from the whitelist")]
    Disallow(Target),
    #[command(about = "Disconnect a player, who can join again")]
    Kick {
        #[command(flatten)]
        target: Target,
        #[arg(long, help = "Shown to the player")]
        reason: Option<String>,
    },
    #[command(about = "Ban a player, who cannot join until pardoned")]
    Ban {
        #[command(flatten)]
        target: Target,
        #[arg(long, help = "Shown to the player")]
        reason: Option<String>,
        #[command(flatten)]
        confirm: Confirm,
    },
    #[command(visible_alias = "unban", about = "Let a banned player join again")]
    Pardon(Target),
}

#[derive(Debug, Subcommand)]
pub enum WhitelistCommand {
    #[command(about = "Let only whitelisted players and operators join")]
    On {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Let anyone join who is not banned")]
    Off {
        #[arg(help = "Server name or id")]
        server: String,
    },
}

impl PlayerCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Ls { server, online } => list(app, server, online).await,
            Self::Op(target) => change(app, target, PlayerChange::Op, "is an operator").await,
            Self::Deop(target) => {
                change(app, target, PlayerChange::Deop, "is not an operator").await
            }
            Self::Allow(target) => {
                change(app, target, PlayerChange::Allow, "is on the whitelist").await
            }
            Self::Disallow(target) => {
                change(
                    app,
                    target,
                    PlayerChange::Disallow,
                    "is not on the whitelist",
                )
                .await
            }
            Self::Kick { target, reason } => {
                change(app, target, PlayerChange::Kick { reason }, "was kicked").await
            }
            Self::Ban {
                target,
                reason,
                confirm,
            } => {
                confirm.ask(format_args!(
                    "Ban {} from {}?",
                    target.player, target.server
                ));
                change(app, target, PlayerChange::Ban { reason }, "is banned").await
            }
            Self::Pardon(target) => {
                change(app, target, PlayerChange::Pardon, "is not banned").await
            }
        }
    }
}

impl WhitelistCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let (server, enabled) = match self {
            Self::On { server } => (server, true),
            Self::Off { server } => (server, false),
        };
        let note = format!(
            "The whitelist of {server} is {}",
            if enabled { "on" } else { "off" }
        );
        app.client()?
            .send(&UpdateWhitelist { server }, &WhitelistUpdate { enabled })
            .await?;
        app.output.note(note);
        Ok(())
    }
}

async fn change(
    app: &App,
    Target { server, player }: Target,
    change: PlayerChange,
    outcome: &str,
) -> Result<(), ClientError> {
    let note = format!("{player} {outcome}");
    app.client()?
        .send(&ChangePlayer { server, player }, &change)
        .await?;
    app.output.note(note);
    Ok(())
}

async fn list(app: &App, server: String, online: bool) -> Result<(), ClientError> {
    let mut found = app.client()?.send(&ListPlayers { server }, &()).await?;
    if online {
        found.players.retain(|player| player.online_since.is_some());
    }
    found
        .players
        .sort_by_cached_key(|player| (player.online_since.is_none(), player.name.to_lowercase()));
    app.output.show(&found, |found| {
        Table::new(
            ["NAME", "SEEN", "OPERATOR", "WHITELISTED", "BANNED"],
            found.players.iter().map(|player| {
                [
                    player.name.clone(),
                    seen(player),
                    yes(player.operator),
                    yes(player.whitelisted),
                    yes(player.ban.is_some()),
                ]
            }),
        )
    })?;
    app.output.note(format_args!(
        "The whitelist is {}",
        if found.whitelist { "on" } else { "off" }
    ));
    Ok(())
}

fn seen(player: &Player) -> String {
    if player.online_since.is_some() {
        "online".to_owned()
    } else {
        player.last_seen.map_or_else(|| "never".to_owned(), date)
    }
}

fn yes(value: bool) -> String {
    if value { "yes" } else { "-" }.to_owned()
}
