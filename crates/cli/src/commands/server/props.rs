use std::collections::BTreeMap;

use api::servers::{GetProperties, UpdateProperties};
use clap::Subcommand;
use client::ClientError;

use crate::app::App;
use crate::ui::{Table, usage_error};

const APPLY_NOTE: &str = "Changes apply the next time the server starts";

#[derive(Debug, Subcommand)]
pub enum PropsCommand {
    #[command(visible_alias = "list", about = "List a server's properties")]
    Ls {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Print the value of a property")]
    Get {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Property key, such as max-players")]
        key: String,
    },
    #[command(
        about = "Set one or more properties",
        after_help = "Example:\n  hestia server props set survival max-players=20 difficulty=hard"
    )]
    Set {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(required = true, value_name = "KEY=VALUE", value_parser = assignment)]
        properties: Vec<(String, String)>,
    },
    #[command(about = "Remove one or more properties, so the server uses its defaults")]
    Unset {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(required = true, value_name = "KEY")]
        keys: Vec<String>,
    },
}

impl PropsCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Ls { server } => {
                let properties = app.client()?.send(&GetProperties { server }, &()).await?;
                app.output.show(&properties, |properties| {
                    Table::new(
                        ["KEY", "VALUE"],
                        properties
                            .iter()
                            .map(|property| [property.key.clone(), property.value.clone()]),
                    )
                })?;
                if properties.is_empty() {
                    app.output.note(
                        "No properties yet, the server writes them when it first starts, \
                         or set them with `hestia server props set`",
                    );
                }
                Ok(())
            }
            Self::Get { server, key } => {
                let properties = app
                    .client()?
                    .send(
                        &GetProperties {
                            server: server.clone(),
                        },
                        &(),
                    )
                    .await?;
                let Some(property) = properties.into_iter().rfind(|property| property.key == key)
                else {
                    usage_error(format_args!("{server} has no property {key}"));
                };
                app.output.show(&property.value, Clone::clone)
            }
            Self::Set { server, properties } => {
                let changes = properties
                    .into_iter()
                    .map(|(key, value)| (key, Some(value)))
                    .collect();
                update(app, server, changes).await
            }
            Self::Unset { server, keys } => {
                let changes = keys.into_iter().map(|key| (key, None)).collect();
                update(app, server, changes).await
            }
        }
    }
}

async fn update(
    app: &App,
    server: String,
    changes: BTreeMap<String, Option<String>>,
) -> Result<(), ClientError> {
    let route = UpdateProperties {
        server: server.clone(),
    };
    app.client()?.send(&route, &changes).await?;
    app.output.note(format_args!(
        "Updated the properties of {server}. {APPLY_NOTE}"
    ));
    Ok(())
}

fn assignment(raw: &str) -> Result<(String, String), String> {
    raw.split_once('=')
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .ok_or_else(|| format!("expected KEY=VALUE, got {raw:?}"))
}
