//! The `config get|set|list` grammar of one server or instance.

use anyhow::{bail, Result};
use clap::Subcommand;
use client::proto::error::{EntryKind, EntryTarget};
use client::proto::game::ConfigEntry;
use client::Client;

use crate::ui::{self, View};

#[derive(Subcommand)]
pub enum ConfigCmd {
    /// Print the value of a setting
    Get {
        /// Setting key (e.g. memory, jvm-args, or a server.properties key)
        key: String,
    },
    /// Set a setting (an empty value clears it)
    Set {
        /// Setting key
        key: String,
        /// New value; a JVM-flag string may start with '-'
        #[arg(allow_hyphen_values = true)]
        value: String,
    },
    /// List every setting
    #[command(visible_alias = "ls")]
    List,
}

pub async fn run_config(client: &Client, target: EntryTarget, cmd: ConfigCmd) -> Result<()> {
    let entry = client.entry();
    match cmd {
        ConfigCmd::Get { key } => match entry.config_get(&target, &key).await? {
            Some(value) => ui::show(View::line(value))?,
            None => bail!("'{key}' is not set"),
        },
        ConfigCmd::Set { key, value } => {
            entry.config_set(&target, &key, &value).await?;
            let next = match target.kind {
                EntryKind::Server => "start",
                EntryKind::Instance => "launch",
            };
            ui::show(View::note(format!("applies from the next {next}")))?;
        }
        ConfigCmd::List => {
            let entries = entry.config_list(&target).await?;
            let defaults = jvm_defaults(client).await;
            show_config_entries(format!("{} config", target.entry), entries, &defaults)?;
        }
    }
    Ok(())
}

/// The launcher-wide `defaults.memory` / `defaults.jvm-args`, empty when unset.
#[derive(Default)]
struct JvmDefaults {
    memory: String,
    jvm_args: String,
}

async fn jvm_defaults(client: &Client) -> JvmDefaults {
    async fn read(client: &Client, key: &str) -> String {
        client
            .config()
            .get(key)
            .await
            .ok()
            .flatten()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default()
    }
    JvmDefaults {
        memory: read(client, "defaults.memory").await,
        jvm_args: read(client, "defaults.jvm-args").await,
    }
}

/// An unset `memory`/`jvm-args` shows the launcher default it inherits.
fn show_config_entries(
    title: impl Into<String>,
    entries: Vec<ConfigEntry>,
    defaults: &JvmDefaults,
) -> Result<()> {
    let rows = entries
        .into_iter()
        .map(|e| {
            let value = if !e.value.is_empty() {
                e.value
            } else {
                match e.key.as_str() {
                    "memory" if !defaults.memory.is_empty() => {
                        format!("{} (default)", defaults.memory)
                    }
                    "jvm-args" if !defaults.jvm_args.is_empty() => {
                        format!("{} (default)", defaults.jvm_args)
                    }
                    _ => e.value,
                }
            };
            vec![e.key, value]
        })
        .collect::<Vec<_>>();
    ui::show(View::table(title, ["KEY", "VALUE"], rows))
}
