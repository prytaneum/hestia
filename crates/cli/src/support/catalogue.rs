//! Editions, flavors and game versions: fetching, picking and listing them.

use anyhow::{bail, Context, Result};
use client::proto::content::ContentKind;
use client::proto::error::EntryKind;
use client::proto::game::{Edition, EditionCatalogue, Flavor, GameVersion, VersionKind};
use client::Client;

use crate::support::names::Names;
use crate::ui::{self, Cell, Spinner, View};

/// The `--edition` flag; java unless asked otherwise.
#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditionArg {
    Java,
    Bedrock,
}

impl From<EditionArg> for Edition {
    fn from(arg: EditionArg) -> Edition {
        match arg {
            EditionArg::Java => Edition::Java,
            EditionArg::Bedrock => Edition::Bedrock,
        }
    }
}

pub async fn fetch_catalogues(client: &Client, kind: EntryKind) -> Result<Vec<EditionCatalogue>> {
    let _spinner = Spinner::start("fetching flavors");
    Ok(client.entry().flavors(kind).await?)
}

pub fn catalogue_for(
    catalogues: Vec<EditionCatalogue>,
    edition: Edition,
) -> Result<EditionCatalogue> {
    catalogues
        .into_iter()
        .find(|catalogue| catalogue.edition == edition)
        .with_context(|| format!("no {} flavors are available", edition_label(edition)))
}

pub async fn fetch_flavors(
    client: &Client,
    kind: EntryKind,
    edition: Edition,
) -> Result<Vec<Flavor>> {
    let catalogue = catalogue_for(fetch_catalogues(client, kind).await?, edition)?;
    Ok(catalogue.flavors)
}

pub async fn fetch_versions(
    client: &Client,
    kind: EntryKind,
    edition: Edition,
    flavor: &str,
) -> Result<Vec<GameVersion>> {
    let _spinner = Spinner::start("fetching versions");
    Ok(client.entry().versions(kind, edition, flavor).await?)
}

/// The flavor as given, which the daemon resolves, otherwise picked from a selector.
pub fn pick_flavor(flavors: Vec<Flavor>, provided: Option<String>) -> Result<String> {
    if flavors.is_empty() {
        bail!("no flavors are available");
    }
    if let Some(name) = provided {
        return Ok(name);
    }
    let labels: Vec<String> = flavors.iter().map(flavor_label).collect();
    let details: Vec<String> = flavors.iter().map(flavor_detail).collect();
    let index = ui::select_detailed("select a flavor", &labels, &details)?;
    Ok(flavors[index].id.clone())
}

/// The version `provided` if the catalogue has it, otherwise picked from a
/// searchable picker.
pub fn pick_version(versions: Vec<GameVersion>, provided: Option<String>) -> Result<String> {
    if versions.is_empty() {
        bail!("no versions are available");
    }
    if let Some(id) = provided {
        if versions.iter().any(|v| v.id == id) {
            return Ok(id);
        }
        bail!("unknown version '{id}' (see `hestia server|instance versions`)");
    }
    let items = versions.iter().map(version_item).collect();
    let index = ui::pick("version", items)?;
    Ok(versions[index].id.clone())
}

pub fn version_item(version: &GameVersion) -> ui::PickerItem {
    ui::PickerItem {
        label: version.id.clone(),
        tag: kind_label(version.kind).to_string(),
        stable: version.kind == VersionKind::Release,
    }
}

/// Interactive fallback for a missing `--downgrade`; errors when stdin is not
/// a terminal so scripts must pass the flag explicitly.
pub fn confirm_downgrade(kind: EntryKind, name: &str, from: &str, to: &str) -> Result<()> {
    let (data, safety) = match kind {
        EntryKind::Server => (
            "a world",
            "the current data is backed up automatically first",
        ),
        EntryKind::Instance => (
            "saves",
            "nothing is backed up first (instances have no backups)",
        ),
    };
    let downgrade = ui::confirm(
        &format!(
            "{to} is older than {from}, and Minecraft cannot load {data} \
             written by a newer version; {safety}"
        ),
        &format!("downgrade '{name}'"),
        "cancel",
    )
    .context("pass --downgrade to allow a downgrade")?;
    if !downgrade {
        bail!("downgrade cancelled");
    }
    Ok(())
}

/// `<server|instance> flavors`, with an EDITION column when there are several.
pub async fn list_flavors(client: &Client, kind: EntryKind) -> Result<()> {
    let (headers, rows) = flavor_table(&fetch_catalogues(client, kind).await?);
    if rows.is_empty() {
        return ui::show(View::empty("no flavors are available"));
    }
    ui::show(View::table("flavors", headers, rows))
}

fn flavor_table(catalogues: &[EditionCatalogue]) -> (Vec<&'static str>, Vec<Vec<Cell>>) {
    let grouped = catalogues.len() > 1;
    let names = Names::of(
        catalogues
            .iter()
            .flat_map(|catalogue| catalogue.flavors.iter().map(|f| f.id.clone())),
    );
    let mut headers = vec!["ID", "NAME", "TAKES", "SUMMARY"];
    if grouped {
        headers.insert(0, "EDITION");
    }
    let rows = catalogues
        .iter()
        .flat_map(|catalogue| {
            let names = &names;
            catalogue.flavors.iter().map(move |f| {
                let mut row = vec![
                    names.show(&f.id).into(),
                    f.name.clone().into(),
                    Cell::list(accepts_label(f), &f.accepts),
                    flavor_detail(f).into(),
                ];
                if grouped {
                    row.insert(
                        0,
                        Cell::token(edition_label(catalogue.edition), &catalogue.edition),
                    );
                }
                row
            })
        })
        .collect();
    (headers, rows)
}

/// `<server|instance> versions`: releases only unless `all`.
pub async fn list_versions(
    client: &Client,
    kind: EntryKind,
    edition: Edition,
    flavor: Option<String>,
    all: bool,
) -> Result<()> {
    let flavors = fetch_flavors(client, kind, edition).await?;
    let flavor = pick_flavor(flavors, flavor)?;
    let rows: Vec<Vec<Cell>> = fetch_versions(client, kind, edition, &flavor)
        .await?
        .iter()
        .filter(|v| all || v.kind == VersionKind::Release)
        .map(|v| {
            vec![
                v.id.clone().into(),
                Cell::token(kind_label(v.kind), &v.kind),
            ]
        })
        .collect();
    if rows.is_empty() {
        return ui::show(View::empty("no versions available"));
    }
    ui::show(View::table(
        format!("{flavor} versions"),
        ["VERSION", "TYPE"],
        rows,
    ))
}

/// One selector line: the name and what it takes.
pub fn flavor_label(flavor: &Flavor) -> String {
    format!("{} ({})", flavor.name, accepts_label(flavor))
}

/// The summary, prefixed with anything this machine is missing, so it is known
/// before the flavor is picked.
pub fn flavor_detail(flavor: &Flavor) -> String {
    let missing: Vec<String> = flavor
        .requires
        .iter()
        .map(|r| format!("needs {} ({})", r.name, r.url))
        .collect();
    match missing.is_empty() {
        true => flavor.summary.clone(),
        false => format!("{} — {}", missing.join(", "), flavor.summary),
    }
}

fn accepts_label(flavor: &Flavor) -> String {
    flavor
        .accepts
        .iter()
        .map(|kind| kind_plural(*kind))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn edition_label(edition: Edition) -> &'static str {
    match edition {
        Edition::Java => "java",
        Edition::Bedrock => "bedrock",
    }
}

pub fn kind_label(kind: VersionKind) -> &'static str {
    match kind {
        VersionKind::Release => "release",
        VersionKind::Snapshot => "snapshot",
        VersionKind::OldBeta => "beta",
        VersionKind::OldAlpha => "alpha",
    }
}

pub fn kind_plural(kind: ContentKind) -> &'static str {
    match kind {
        ContentKind::Mod => "mods",
        ContentKind::Modpack => "modpacks",
        ContentKind::ResourcePack => "resourcepacks",
        ContentKind::Shader => "shaders",
        ContentKind::DataPack => "datapacks",
        ContentKind::Plugin => "plugins",
        ContentKind::BehaviorPack => "behaviorpacks",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue(edition: Edition, ids: &[&str]) -> EditionCatalogue {
        EditionCatalogue {
            edition,
            rules: Vec::new(),
            flavors: ids
                .iter()
                .map(|id| Flavor {
                    id: id.to_string(),
                    ..Default::default()
                })
                .collect(),
            name_key: None,
        }
    }

    #[test]
    fn several_catalogues_group_by_edition() {
        let (headers, rows) = flavor_table(&[
            catalogue(Edition::Java, &["vanilla", "fabric"]),
            catalogue(Edition::Bedrock, &["vanilla"]),
        ]);
        assert_eq!(headers[0], "EDITION");
        let lead: Vec<_> = rows.iter().map(|r| (r[0].text(), r[1].text())).collect();
        assert_eq!(
            lead,
            [
                ("java", "vanilla"),
                ("java", "fabric"),
                ("bedrock", "vanilla")
            ]
        );
    }

    #[test]
    fn a_missing_edition_is_a_clear_error() {
        let err = catalogue_for(vec![catalogue(Edition::Java, &[])], Edition::Bedrock).unwrap_err();
        assert_eq!(err.to_string(), "no bedrock flavors are available");
    }
}
