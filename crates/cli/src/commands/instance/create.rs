//! `hestia instance create`: the wizard for whatever is missing, else the flags.

use anyhow::Result;
use client::proto::error::EntryKind;
use client::proto::game::{ConfigEntry, Edition};
use client::Client;

use super::entry;
use crate::support::catalogue::{
    catalogue_for, fetch_catalogues, fetch_flavors, fetch_versions, pick_flavor, pick_version,
};
use crate::support::names::Names;
use crate::support::wizard::{self, Field, WizardOutcome, WizardSeed};
use crate::ui::{self, Spinner, View};

pub(super) async fn run(
    client: &Client,
    flavor: Option<String>,
    version: Option<String>,
    loader: Option<String>,
    name: Option<String>,
    memory: Option<String>,
) -> Result<()> {
    let fully_specified = flavor.is_some() && version.is_some() && name.is_some();
    if ui::is_interactive() && !fully_specified {
        return run_wizard(client, flavor, version, loader, name, memory).await;
    }
    let flavors = fetch_flavors(client, EntryKind::Instance, Edition::Java).await?;
    let names = Names::of(flavors.iter().map(|f| f.id.clone()));
    let flavor = pick_flavor(flavors, flavor)?;
    let versions = fetch_versions(client, EntryKind::Instance, Edition::Java, &flavor).await?;
    let version = pick_version(versions, version)?;
    let name = name.unwrap_or_else(|| format!("{}-{version}", names.show(&flavor)));
    let config = memory
        .map(|memory| ConfigEntry {
            key: "memory".into(),
            value: memory,
        })
        .into_iter()
        .collect();

    let instance = {
        let _spinner = Spinner::start("resolving profile");
        client
            .instance()
            .create(&name, &flavor, &version, loader, config)
            .await?
    };
    ui::show(View::line(format!("instance '{}' created", instance.name)))?;
    entry::show_info(client, &instance).await
}

async fn run_wizard(
    client: &Client,
    flavor: Option<String>,
    version: Option<String>,
    loader: Option<String>,
    name: Option<String>,
    memory: Option<String>,
) -> Result<()> {
    let catalogue = catalogue_for(
        fetch_catalogues(client, EntryKind::Instance).await?,
        Edition::Java,
    )?;
    let seed = WizardSeed {
        kind: EntryKind::Instance,
        catalogues: vec![catalogue],
        edition: Some(Edition::Java),
        flavor,
        version,
        name,
        loader,
        eula: true,
        fields: vec![Field::text("memory", "memory", "JVM default", memory)],
        extra: Vec::new(),
    };
    match wizard::run(client, seed).await? {
        None => ui::show(View::note("cancelled")),
        Some(WizardOutcome::Instance(instance)) => {
            ui::show(View::line(format!("instance '{}' created", instance.name)))?;
            entry::show_info(client, &instance).await
        }
        Some(WizardOutcome::Server(_)) => unreachable!("instance wizard created a server"),
    }
}
