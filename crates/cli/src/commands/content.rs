use std::io::{self, IsTerminal, Read};

use api::catalog::{
    KeyStatus, ListProviders, ProviderInfo, ProviderKey, RemoveProviderKey, SetProviderKey,
};
use clap::Subcommand;
use client::ClientError;
use console::Term;

use crate::app::App;
use crate::ui::{Confirm, Table, usage_error};

const NO_KEY_NEEDED: &str = "-";

#[derive(Debug, Subcommand)]
pub enum ContentCommand {
    #[command(about = "List where the daemon finds content, and whether an API key is missing")]
    Providers,
    #[command(subcommand, about = "Manage the API keys the daemon uses")]
    Key(KeyCommand),
}

#[derive(Debug, Subcommand)]
pub enum KeyCommand {
    #[command(
        about = "Set a provider's key, read from a prompt or stdin",
        after_help = "Example:\n  hestia content key set curseforge"
    )]
    Set {
        #[arg(help = "Provider id, as `hestia content providers` lists it")]
        provider: String,
    },
    #[command(visible_alias = "remove", about = "Remove a provider's key")]
    Rm {
        #[arg(help = "Provider id, as `hestia content providers` lists it")]
        provider: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

impl ContentCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Providers => {
                let providers = app.client()?.send(&ListProviders {}, &()).await?;
                app.output.show(&providers, |providers| table(providers))
            }
            Self::Key(command) => command.run(app).await,
        }
    }
}

impl KeyCommand {
    async fn run(self, app: &App) -> Result<(), ClientError> {
        let client = app.client()?;
        let (provider, status) = match self {
            Self::Set { provider } => {
                let key = read(&provider).map_err(|source| ClientError::Io {
                    target: "key".to_owned(),
                    source,
                })?;
                if key.is_empty() {
                    usage_error("the key is empty, remove it with `hestia content key rm`");
                }
                let route = SetProviderKey {
                    provider: provider.clone(),
                };
                (provider, client.send(&route, &ProviderKey { key }).await?)
            }
            Self::Rm { provider, confirm } => {
                confirm.ask(format_args!(
                    "Remove the {provider} API key from the daemon?"
                ));
                let route = RemoveProviderKey {
                    provider: provider.clone(),
                };
                (provider, client.send(&route, &()).await?)
            }
        };
        app.output.show(&status, |status| {
            format!("{provider}: {}", describe(status))
        })
    }
}

fn read(provider: &str) -> io::Result<String> {
    let mut key = String::new();
    if io::stdin().is_terminal() {
        let terminal = Term::stderr();
        terminal.write_str(&format!("{provider} API key: "))?;
        key = terminal.read_secure_line()?;
    } else {
        io::stdin().read_to_string(&mut key)?;
    }
    Ok(key.trim().to_owned())
}

fn table(providers: &[ProviderInfo]) -> Table<3> {
    Table::new(
        ["PROVIDER", "NAME", "API KEY"],
        providers.iter().map(|provider| {
            [
                provider.id.clone(),
                provider.name.clone(),
                provider
                    .key
                    .as_ref()
                    .map_or_else(|| NO_KEY_NEEDED.to_owned(), describe),
            ]
        }),
    )
}

fn describe(status: &KeyStatus) -> String {
    match (status.custom, status.built_in) {
        (true, _) => "using the key you set".to_owned(),
        (false, true) => "using the built-in key".to_owned(),
        (false, false) => format!("no key, get one at {}", status.url),
    }
}
