use std::io::{self, IsTerminal, Read};

use api::content::{
    CurseForgeKey, GetCurseForgeKey, KeyStatus, RemoveCurseForgeKey, SetCurseForgeKey,
};
use clap::Subcommand;
use client::ClientError;
use console::Term;

use crate::app::App;
use crate::ui::{Confirm, usage_error};

const PROMPT: &str = "CurseForge API key: ";

#[derive(Debug, Subcommand)]
pub enum ContentCommand {
    #[command(subcommand, about = "Manage the daemon's CurseForge API key")]
    Key(KeyCommand),
}

#[derive(Debug, Subcommand)]
pub enum KeyCommand {
    #[command(
        about = "Set the key, read from a prompt or stdin",
        after_help = "Get a key at https://console.curseforge.com"
    )]
    Set,
    #[command(about = "Show which key the daemon uses, never the key itself")]
    Show,
    #[command(visible_alias = "remove", about = "Remove the key that was set")]
    Rm {
        #[command(flatten)]
        confirm: Confirm,
    },
}

impl ContentCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let Self::Key(command) = self;
        let client = app.client()?;
        let status = match command {
            KeyCommand::Set => {
                let key = read().map_err(|source| ClientError::Io {
                    target: "key".to_owned(),
                    source,
                })?;
                if key.is_empty() {
                    usage_error("the key is empty, remove it with `hestia content key rm`");
                }
                client
                    .send(&SetCurseForgeKey {}, &CurseForgeKey { key })
                    .await?
            }
            KeyCommand::Show => client.send(&GetCurseForgeKey {}, &()).await?,
            KeyCommand::Rm { confirm } => {
                confirm.ask("Remove the CurseForge API key from the daemon?");
                client.send(&RemoveCurseForgeKey {}, &()).await?
            }
        };
        app.output.show(&status, describe)
    }
}

fn read() -> io::Result<String> {
    let mut key = String::new();
    if io::stdin().is_terminal() {
        let terminal = Term::stderr();
        terminal.write_str(PROMPT)?;
        key = terminal.read_secure_line()?;
    } else {
        io::stdin().read_to_string(&mut key)?;
    }
    Ok(key.trim().to_owned())
}

fn describe(status: &KeyStatus) -> &'static str {
    match (status.custom, status.built_in) {
        (true, _) => "The daemon uses the CurseForge API key you set",
        (false, true) => "The daemon uses its built-in CurseForge API key",
        (false, false) => {
            "The daemon has no CurseForge API key, set one with `hestia content key set`"
        }
    }
}
