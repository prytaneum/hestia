//! What a server and an instance are both asked to do by name.

use anyhow::Result;
use client::proto::error::EntryTarget;
use client::Client;

use crate::ui::{self, Spinner, View};

/// The first item whose id or name the user's reference names.
pub fn find_by_reference<T>(
    items: impl IntoIterator<Item = T>,
    reference: &str,
    id_and_name: impl Fn(&T) -> (&str, &str),
) -> Option<T> {
    items.into_iter().find(|item| {
        let (id, name) = id_and_name(item);
        client::proto::wire::reference_matches(reference, id, name)
    })
}

/// `name (flavor game_version)`, the selector line for a server or instance.
pub fn entry_label(name: &str, flavor: &str, game_version: &str) -> String {
    format!("{name} ({flavor} {game_version})")
}

pub async fn rename_entry(client: &Client, target: EntryTarget, new_name: &str) -> Result<()> {
    let renamed = {
        let _spinner = Spinner::start(format!("renaming '{}'", target.entry));
        client.entry().rename(&target, new_name).await?
    };
    ui::show(View::line(format!(
        "{} '{}' renamed to '{}' (id {})",
        target.kind, target.entry, renamed.name, renamed.id
    )))
}

pub async fn remove_entry(client: &Client, target: EntryTarget) -> Result<()> {
    {
        let _spinner = Spinner::start(format!("removing '{}'", target.entry));
        client.entry().remove(&target).await?;
    }
    ui::show(View::line(format!(
        "{} '{}' removed",
        target.kind, target.entry
    )))
}
