//! The verbs on installed plugins and their repositories.

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use proto::error::ErrorInfo;
use proto::plugin::{EntryScope, PluginReleaseParams, PluginSource};

use super::approval::{
    approve, choose, entries_text, pick_entries, show_granted, show_plan, state_name, ChoiceArgs,
    EntryArgs,
};
use crate::support::daemon::connect;
use crate::ui::{self, View};

#[derive(Subcommand)]
pub enum ManageCmd {
    /// Every plugin and its state
    List,
    /// Enable a plugin, and what it requires
    Enable { id: String },
    /// Disable a plugin, asking first when others need it
    Disable {
        id: String,
        /// Also disable the plugins that need it, without prompting
        #[arg(long)]
        yes: bool,
    },
    /// Install a plugin from a directory (needs `plugins.developer`)
    Add {
        path: String,
        #[command(flatten)]
        choice: ChoiceArgs,
        /// Approve what it asks for without prompting
        #[arg(long)]
        yes: bool,
    },
    /// Install a plugin from a repository you added
    Get {
        repository: String,
        id: String,
        /// A version other than the newest
        #[arg(long)]
        version: Option<String>,
        #[command(flatten)]
        choice: ChoiceArgs,
        /// Approve what it asks for without prompting
        #[arg(long)]
        yes: bool,
    },
    /// Check every repository for newer versions of what is installed
    Updates,
    /// Update a plugin, showing first anything it asks for beyond what you approved
    Update {
        id: String,
        #[command(flatten)]
        entries: EntryArgs,
        /// Approve a widened update without prompting
        #[arg(long)]
        yes: bool,
    },
    /// The repositories plugins come from
    Repo {
        #[command(subcommand)]
        cmd: RepoCmd,
    },
    /// Grant an optional permission of an installed plugin
    Grant {
        id: String,
        permission: String,
        #[command(flatten)]
        entries: EntryArgs,
    },
    /// Choose the servers and instances an installed plugin may reach
    #[command(group(clap::ArgGroup::new("scope").required(true).multiple(false).args(["all", "entry", "none"])))]
    Entries {
        id: String,
        /// Let it reach every server and instance
        #[arg(long)]
        all: bool,
        /// Let it reach this server or instance; repeat for more
        #[arg(long, value_name = "ENTRY")]
        entry: Vec<String>,
        /// Let it reach none
        #[arg(long)]
        none: bool,
    },
    /// Revoke an optional permission of an installed plugin
    Revoke { id: String, permission: String },
    /// Delete an installed plugin
    Remove { id: String },
    /// Print a plugin's readme
    Readme {
        id: String,
        /// Read the listing in this repository instead of the installed plugin
        #[arg(long)]
        repository: Option<String>,
    },
    /// A plugin's secrets
    Secret {
        #[command(subcommand)]
        cmd: SecretCmd,
    },
}

#[derive(Subcommand)]
pub enum RepoCmd {
    /// Every repository and the key pinned for it
    List,
    /// Add a repository from the link its publisher shares
    Add {
        /// The index URL; a `#key=<minisign key>` ending makes the index verify under that
        /// key, otherwise you are asked to trust the key the index names
        link: String,
        /// Trust it without prompting
        #[arg(long)]
        yes: bool,
    },
    /// Forget a repository; what it installed stays but no longer updates
    Remove { id: String },
}

#[derive(Subcommand)]
pub enum SecretCmd {
    /// Store a secret, typed without echo or read from stdin
    Set { id: String, key: String },
}

fn scope_text_of(scope: Option<&EntryScope>) -> String {
    match scope {
        None => String::new(),
        Some(scope) if scope.all => "all".to_owned(),
        Some(scope) => format!("{} chosen", scope.ids.len()),
    }
}

fn source_name(source: PluginSource) -> &'static str {
    match source {
        PluginSource::Builtin => "built in",
        PluginSource::Dev => "dev",
        PluginSource::Repository => "repository",
    }
}

pub(super) async fn run(cmd: ManageCmd) -> Result<()> {
    let client = connect().await?;
    match cmd {
        ManageCmd::List => {
            let plugins = client.plugin().list().await?;
            if plugins.is_empty() {
                return ui::show(View::note("no plugins"));
            }
            let rows = plugins
                .into_iter()
                .map(|p| {
                    vec![
                        p.id,
                        p.name,
                        p.version,
                        state_name(p.state).to_string(),
                        source_name(p.source).to_string(),
                        p.requires.join(", "),
                        p.optional.join(", "),
                        scope_text_of(p.entries.as_ref()),
                    ]
                })
                .collect();
            ui::show(View::table(
                "plugins",
                [
                    "ID", "NAME", "VERSION", "STATE", "SOURCE", "REQUIRES", "OPTIONAL", "ENTRIES",
                ],
                rows,
            ))?;
        }
        ManageCmd::Enable { id } => {
            let plugin = client.plugin().enable(&id).await?;
            ui::show(View::line(format!("enabled {}", plugin.id)))?;
        }
        ManageCmd::Disable { id, yes } => {
            let plugin = match client.plugin().disable(&id, yes).await {
                Err(error) => match client::error_info(&error) {
                    ErrorInfo::PluginRequired { dependents, .. } => {
                        ui::show(View::note(format!(
                            "{id} is needed by {}, which would be disabled too",
                            dependents.join(", ")
                        )))?;
                        approve("Disable them all?", false)?;
                        client.plugin().disable(&id, true).await?
                    }
                    _ => return Err(error.into()),
                },
                Ok(plugin) => plugin,
            };
            ui::show(View::line(format!("disabled {}", plugin.id)))?;
        }
        ManageCmd::Add { path, choice, yes } => {
            let path = std::fs::canonicalize(&path)
                .with_context(|| format!("cannot read {path}"))?
                .to_string_lossy()
                .into_owned();
            let inspection = client.plugin().inspect(&path).await?;
            show_plan(&inspection)?;
            approve("Install it with these permissions?", yes)?;
            let choice = choose(&client, &inspection.grant, choice, yes).await?;
            let plugin = client
                .plugin()
                .install(&path, &inspection.approval_digest, choice)
                .await?;
            ui::show(View::line(format!(
                "installed {} ({})",
                plugin.id,
                state_name(plugin.state)
            )))?;
            show_granted(&plugin)?;
        }
        ManageCmd::Get {
            repository,
            id,
            version,
            choice,
            yes,
        } => {
            let release = PluginReleaseParams {
                repository,
                id,
                version,
            };
            let inspection = client.plugin().inspect_release(&release).await?;
            show_plan(&inspection)?;
            approve("Install it with these permissions?", yes)?;
            let choice = choose(&client, &inspection.grant, choice, yes).await?;
            let plugin = client
                .plugin()
                .install_release(release, &inspection.approval_digest, choice)
                .await?;
            ui::show(View::line(format!(
                "installed {} {} ({})",
                plugin.id,
                plugin.version,
                state_name(plugin.state)
            )))?;
            show_granted(&plugin)?;
        }
        ManageCmd::Grant {
            id,
            permission,
            entries,
        } => {
            let mut plugin = client
                .plugin()
                .set_permission(&id, &permission, true)
                .await?;
            if let Some(scope) = entries.scope() {
                plugin = client.plugin().set_entries(&id, scope).await?;
            }
            ui::show(View::line(format!("granted {permission} to {id}")))?;
            if let Some(scope) = &plugin.entries {
                ui::show(View::note(format!("it may reach {}", entries_text(scope))))?;
            }
        }
        ManageCmd::Entries {
            id,
            all,
            entry,
            none: _,
        } => {
            let scope = EntryScope { all, ids: entry };
            let plugin = client.plugin().set_entries(&id, scope).await?;
            let reach = plugin.entries.unwrap_or_default();
            ui::show(View::line(format!(
                "{id} may reach {}",
                entries_text(&reach)
            )))?;
        }
        ManageCmd::Revoke { id, permission } => {
            client
                .plugin()
                .set_permission(&id, &permission, false)
                .await?;
            ui::show(View::line(format!("revoked {permission} from {id}")))?;
        }
        ManageCmd::Updates => {
            let found = client.plugin().updates().await?;
            for failure in &found.failed {
                ui::show(View::note(format!(
                    "{}: not checked: {}",
                    failure.repository, failure.detail
                )))?;
            }
            for revoked in &found.revoked {
                ui::show(View::note(format!(
                    "{} {} is revoked by {} and disabled{}",
                    revoked.id,
                    revoked.version,
                    revoked.repository,
                    match revoked.reason.is_empty() {
                        true => String::new(),
                        false => format!(": {}", revoked.reason),
                    }
                )))?;
            }
            if found.updates.is_empty() {
                return ui::show(View::note("every plugin is up to date"));
            }
            let rows = found
                .updates
                .into_iter()
                .map(|u| vec![u.id, u.repository, u.installed, u.available])
                .collect();
            ui::show(View::table(
                "updates",
                ["ID", "REPOSITORY", "INSTALLED", "AVAILABLE"],
                rows,
            ))?;
        }
        ManageCmd::Update { id, entries, yes } => {
            let update = client.plugin().inspect_update(&id).await?;
            if update.widened {
                ui::show(View::note(format!(
                    "{} {} asks for more than you approved for {}",
                    id, update.inspection.version, update.installed
                )))?;
                show_plan(&update.inspection)?;
                approve("Update with these permissions?", yes)?;
            }
            let held = client
                .plugin()
                .list()
                .await?
                .into_iter()
                .find(|p| p.id == id)
                .and_then(|p| p.entries);
            let adds_entries = held.is_none()
                && update
                    .inspection
                    .grant
                    .permissions
                    .iter()
                    .any(|p| p.entries && !p.optional);
            let scope = match entries.scope() {
                Some(scope) => Some(scope),
                None if adds_entries && ui::is_interactive() && !yes => {
                    Some(pick_entries(&client).await?)
                }
                None => None,
            };
            let plugin = client
                .plugin()
                .update(&id, &update.inspection.approval_digest, scope)
                .await?;
            ui::show(View::line(format!(
                "updated {} to {} ({})",
                plugin.id,
                plugin.version,
                state_name(plugin.state)
            )))?;
        }
        ManageCmd::Repo { cmd } => match cmd {
            RepoCmd::List => {
                let rows = client
                    .plugin()
                    .repositories()
                    .await?
                    .into_iter()
                    .map(|r| vec![r.id, r.url, r.signer])
                    .collect();
                ui::show(View::table("repositories", ["ID", "URL", "SIGNER"], rows))?;
            }
            RepoCmd::Add { link, yes } => {
                let preview = client.plugin().inspect_repository(&link).await?;
                ui::show(View::detail(vec![
                    ("Repository", preview.id.clone()),
                    ("URL", preview.url.clone()),
                    ("Signed by", preview.signer.clone()),
                    ("Plugins", preview.plugins.to_string()),
                ]))?;
                if !preview.verified {
                    ui::show(View::note(
                        "the key comes from the repository itself; compare it with what the \
                         publisher gives you before trusting it",
                    ))?;
                }
                approve("Trust this repository?", yes)?;
                let repository = client
                    .plugin()
                    .add_repository(&link, &preview.signer)
                    .await?;
                ui::show(View::line(format!(
                    "added {} (signer {})",
                    repository.id, repository.signer
                )))?;
            }
            RepoCmd::Remove { id } => {
                client.plugin().remove_repository(&id).await?;
                ui::show(View::line(format!("removed {id}")))?;
            }
        },
        ManageCmd::Remove { id } => {
            client.plugin().remove(&id).await?;
            ui::show(View::line(format!("removed {id}")))?;
        }
        ManageCmd::Readme { id, repository } => {
            let readme = match repository {
                Some(repository) => client.plugin().listing_readme(&repository, &id).await?,
                None => client.plugin().readme(&id).await?,
            };
            match readme.text {
                Some(text) => ui::show(View::line(text))?,
                None => ui::show(View::note(format!("{id} has no readme")))?,
            }
        }
        ManageCmd::Secret {
            cmd: SecretCmd::Set { id, key },
        } => {
            let value = ui::prompt_secret(&format!("{key} for {id}"))?;
            if value.is_empty() {
                bail!("no value given");
            }
            client.plugin().set_secret(&id, &key, &value).await?;
            ui::show(View::line(format!("stored {key} for {id}")))?;
        }
    }
    Ok(())
}
