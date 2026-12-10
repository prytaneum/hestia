//! `hestia updates`: the content updates the daemon's own checks already found,
//! so nothing here asks upstream. The server and instance lists count them.

use std::collections::HashMap;

use anyhow::{bail, Result};
use clap::Args;
use client::proto::content::EntryUpdates;
use client::proto::error::{EntryKind, ErrorInfo};
use client::{Client, IpcError};

use crate::commands::content;
use crate::support::catalogue::kind_plural;
use crate::support::daemon::connect;
use crate::ui::{self, Cell, View};

#[derive(Args)]
pub struct Updates {
    /// Apply them: every entry with an update moves to the newest versions,
    /// passing held items by
    #[arg(long)]
    apply: bool,
}

pub async fn run(args: Updates) -> Result<()> {
    let client = connect().await?;
    let entries: Vec<_> = known_updates(&client)
        .await?
        .into_iter()
        .filter(|e| e.updates.iter().any(|u| u.updatable))
        .collect();
    if entries.is_empty() {
        return ui::show(View::note("no content updates known"));
    }
    let rows = entries
        .iter()
        .flat_map(|e| {
            e.updates.iter().filter(|u| u.updatable).map(|u| {
                vec![
                    e.name.clone(),
                    e.target.kind.to_string(),
                    u.title.clone(),
                    kind_plural(u.kind).to_string(),
                    u.current_version_number.clone(),
                    u.latest_version_number.clone(),
                    if u.held { "held" } else { "-" }.to_string(),
                ]
            })
        })
        .collect();
    ui::show(View::table(
        "content updates",
        ["ENTRY", "TYPE", "ITEM", "KIND", "CURRENT", "LATEST", "HELD"],
        rows,
    ))?;
    if !args.apply {
        return ui::show(View::note("apply them with `hestia updates --apply`"));
    }

    let mut failed = 0usize;
    let mut applied = 0usize;
    for entry in &entries {
        let mut kinds = Vec::new();
        for update in entry.updates.iter().filter(|u| u.updatable && !u.held) {
            if !kinds.contains(&update.kind) {
                kinds.push(update.kind);
            }
        }
        for kind in kinds {
            applied += 1;
            let outcome = content::update(
                &client,
                entry.target.kind,
                kind,
                &entry.target.entry,
                Vec::new(),
                None,
            )
            .await;
            if let Err(e) = outcome {
                failed += 1;
                ui::show(View::warning(format!(
                    "'{}' {}: {e:#}",
                    entry.name,
                    kind_plural(kind)
                )))?;
            }
        }
    }
    if applied == 0 {
        return ui::show(View::note(
            "every update is held — `<kind> unhold <item>` lets one move",
        ));
    }
    if failed > 0 {
        bail!("{failed} update batch(es) did not apply");
    }
    Ok(())
}

/// Known update counts by entry id. Empty when the daemon cannot say: a list
/// view must not fail over one column.
pub(super) async fn update_counts(client: &Client, kind: EntryKind) -> HashMap<String, usize> {
    match client.content().available_updates(kind).await {
        Ok(entries) => entries
            .into_iter()
            .map(|e| {
                let count = e.updates.iter().filter(|u| u.updatable).count();
                (e.target.entry, count)
            })
            .collect(),
        Err(e) => {
            tracing::debug!(error = %e, "no update counts");
            HashMap::new()
        }
    }
}

pub(super) fn updates_cell(counts: &HashMap<String, usize>, id: &str) -> Cell {
    match counts.get(id).filter(|n| **n > 0) {
        Some(count) => Cell::count(*count),
        None => Cell::absent("-"),
    }
}

/// A disabled plugin or a signed-out account leaves its kind out.
async fn known_updates(client: &Client) -> Result<Vec<EntryUpdates>, IpcError> {
    let mut known = Vec::new();
    for kind in [EntryKind::Server, EntryKind::Instance] {
        match client.content().available_updates(kind).await {
            Ok(entries) => known.extend(entries),
            Err(error)
                if matches!(
                    client::error_info(&error),
                    ErrorInfo::PluginDisabled { .. } | ErrorInfo::SignInRequired
                ) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(known)
}
