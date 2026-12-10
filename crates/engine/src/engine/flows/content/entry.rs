//! The entry shape a content operation works against, and the rules that depend
//! only on it: what the entry accepts, which loader its version lookups filter
//! by, and where a managed file lands.

use std::path::PathBuf;

use anyhow::{bail, Result};
use minecraft::data::properties;
use proto::content::{ContentAddSpec, ContentKind, ContentProject, SideSupport};
use proto::error::EntryKind;

use crate::content::install;
use crate::edition::accepted_kinds;
use crate::engine::Engine;
use crate::game::Side;
use proto::minecraft::Edition;

/// Which entry a content or pack flow is about. The side is a value the flow
/// matches on, not a verb it duplicates.
#[derive(Clone, Copy)]
pub enum EntryRef<'a> {
    Server(&'a str),
    Instance(&'a str),
}

/// The entry-shape a content operation needs, independent of whether the entry
/// is a server or an instance.
pub(in crate::engine::flows) struct EntryContent {
    pub(in crate::engine::flows) id: String,
    pub(in crate::engine::flows) name: String,
    pub(in crate::engine::flows) entry_dir: PathBuf,
    pub(in crate::engine::flows) data_dir: PathBuf,
    pub(in crate::engine::flows) game_version: String,
    pub(in crate::engine::flows) flavor: String,
    pub(in crate::engine::flows) side: Side,
    pub(in crate::engine::flows) edition: Edition,
}

impl From<Side> for EntryKind {
    fn from(side: Side) -> Self {
        match side {
            Side::Server => EntryKind::Server,
            Side::Client => EntryKind::Instance,
        }
    }
}

impl<'a> EntryRef<'a> {
    pub(in crate::engine::flows) fn new(kind: EntryKind, reference: &'a str) -> Self {
        match kind {
            EntryKind::Server => EntryRef::Server(reference),
            EntryKind::Instance => EntryRef::Instance(reference),
        }
    }

    pub(in crate::engine::flows) fn kind(self) -> EntryKind {
        match self {
            EntryRef::Server(_) => EntryKind::Server,
            EntryRef::Instance(_) => EntryKind::Instance,
        }
    }
}

impl EntryContent {
    pub(in crate::engine::flows) fn entry(&self) -> (EntryKind, &str) {
        (self.side.into(), &self.id)
    }

    /// The entry's worlds, data-relative: a server's single `level-name`, an
    /// instance's save folders.
    pub(in crate::engine::flows) fn worlds(&self) -> Vec<String> {
        match self.side {
            Side::Server => vec![properties::level_name(&self.data_dir)],
            Side::Client => crate::instances::save_worlds(&self.data_dir),
        }
    }
}

impl Engine {
    /// Refuse a kind the entry cannot load, naming what it can. Composed from
    /// two independent facts: what the *flavor's* loader consumes (mods on
    /// fabric, plugins on paper, nothing on vanilla) and what the *side* reads
    /// for itself — a client its resourcepacks and shaders, either side the
    /// datapacks that are world data rather than loader content.
    pub(super) fn ensure_accepts(&self, ctx: &EntryContent, requested: ContentKind) -> Result<()> {
        let accepts = self.accepted_kinds(ctx);
        if accepts.contains(&requested) {
            return Ok(());
        }
        bail!(proto::error::ErrorInfo::ContentKindRejected {
            entry: ctx.side.into(),
            flavor: ctx.flavor.clone(),
            requested,
            accepts,
        })
    }

    pub(in crate::engine::flows) fn accepted_kinds(&self, ctx: &EntryContent) -> Vec<ContentKind> {
        accepted_kinds(
            ctx.side,
            ctx.edition,
            self.minecraft().loads(ctx.side, ctx.edition, &ctx.flavor),
        )
    }

    /// The loader names a kind's versions are filtered by: those the entry's
    /// flavor declares for whatever it loads (a mod on fabric, a plugin on
    /// paper), and the `datapack` pseudo-loader for datapacks — Modrinth types
    /// datapacks as mods carrying that loader, so the filter is what selects the
    /// datapack file over a jar. A flavor says which other loaders it runs;
    /// Folia, for one, never claims `paper`, because a plugin that never
    /// claimed Folia support deadlocks on its regionised scheduler.
    pub(super) fn content_loaders(&self, kind: ContentKind, ctx: &EntryContent) -> Vec<String> {
        match kind {
            ContentKind::Mod | ContentKind::Plugin => {
                self.minecraft()
                    .content_loaders(ctx.side, ctx.edition, &ctx.flavor)
            }
            ContentKind::DataPack => vec!["datapack".to_string()],
            _ => Vec::new(),
        }
    }

    /// What a server of this flavor can take. Published on the entry views so a
    /// front-end renders the daemon's answer instead of keeping its own copy of
    /// the flavor table — the same no-drift rule the wire contracts follow.
    pub fn server_accepts(&self, edition: Edition, flavor: &str) -> Vec<ContentKind> {
        accepted_kinds(
            Side::Server,
            edition,
            self.minecraft().loads(Side::Server, edition, flavor),
        )
    }

    pub fn instance_accepts(&self, flavor: &str) -> Vec<ContentKind> {
        accepted_kinds(
            Side::Client,
            Edition::Java,
            self.minecraft().loads(Side::Client, Edition::Java, flavor),
        )
    }
}

/// Reject content the platform marks unsupported for the entry's side
/// (`Unknown` passes — the platform did not say). Datapacks are exempt: they
/// run on the server side of any world, including a client's integrated server,
/// so a source's client-side flag must not block installing one on an instance.
/// Judged by the *requested* kind — Modrinth types datapacks as mod projects,
/// so `project.kind` would miss the exemption.
pub(super) fn side_gate(
    requested: ContentKind,
    project: &ContentProject,
    side: Side,
) -> Result<()> {
    if requested == ContentKind::DataPack {
        return Ok(());
    }
    let support = match side {
        Side::Server => project.server_side,
        Side::Client => project.client_side,
    };
    if support == SideSupport::Unsupported {
        bail!(
            "'{}' does not support the {} side",
            project.title,
            side.noun()
        );
    }
    Ok(())
}

/// The save worlds a datapack batch targets, data-relative: an instance's
/// chosen (and validated) saves, empty meaning every world it has now or grows
/// later. A server has one world, so its selection is always empty; so is every
/// non-datapack kind, which mirrors into a flat dir.
pub(super) fn datapack_worlds(ctx: &EntryContent, spec: &ContentAddSpec) -> Result<Vec<String>> {
    if spec.kind != ContentKind::DataPack || ctx.side == Side::Server {
        return Ok(Vec::new());
    }
    let mut worlds = Vec::new();
    for world in &spec.worlds {
        let requested = world.trim();
        if requested.is_empty() {
            continue;
        }
        if !ctx.data_dir.join("saves").join(requested).is_dir() {
            bail!(proto::error::ErrorInfo::WorldNotFound {
                world: requested.to_string()
            });
        }
        let resolved = format!("saves/{requested}");
        if !worlds.contains(&resolved) {
            worlds.push(resolved);
        }
    }
    Ok(worlds)
}

/// The managed path a kind's file occupies under the entry root — the source of
/// truth every mirror is placed from.
pub(in crate::engine::flows) fn content_target(
    ctx: &EntryContent,
    kind: ContentKind,
    filename: &str,
) -> Result<PathBuf> {
    Ok(ctx.entry_dir.join(install::kind_dir(kind)?).join(filename))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_gate_waives_datapacks_by_requested_kind() {
        // Modrinth types datapacks as mod projects, often client-unsupported.
        let project = ContentProject {
            kind: ContentKind::Mod,
            client_side: SideSupport::Unsupported,
            ..ContentProject::default()
        };
        assert!(side_gate(ContentKind::DataPack, &project, Side::Client).is_ok());
        assert!(side_gate(ContentKind::Mod, &project, Side::Client).is_err());
    }
}
