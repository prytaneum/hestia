mod frame;
mod install;
mod lifecycle;
mod load;

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use proto::error::IoOp;
use proto::plugin::{Contributes, Dependency, Grant, SignerInfo};

use super::providers::Offers;
use crate::bundle::Catalogue;
use crate::commands::{CommandDecl, ScheduleDecl};
use crate::entries::Entries;
use crate::error::{PackageError, PluginError};
use crate::install::{Approval, Package, Source};
use crate::runtime::{Loaded, Reach};
use crate::trust::TrustError;

const SECRETS: &str = "secrets";

pub(crate) enum Component {
    Loaded(Loaded),
    Absent,
    Unloaded,
}

#[derive(Clone)]
pub(crate) struct Ui {
    pub entry: String,
    pub digest: String,
}

pub(crate) struct Guest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub source: Source,
    pub(in crate::registry) granted: Vec<String>,
    pub(in crate::registry) grant: Grant,
    pub(in crate::registry) signer: Option<SignerInfo>,
    pub requires: Vec<String>,
    providers: Vec<String>,
    pub dependencies: Vec<Dependency>,
    pub commands: Vec<CommandDecl>,
    pub contributes: Contributes,
    pub schedules: Vec<ScheduleDecl>,
    pub optional: Vec<String>,
    pub scoped: bool,
    pub summary: Option<String>,
    pub has_icon: bool,
    pub has_readme: bool,
    pub entries: Entries,
    /// What a UI module's calls run under; a component carries its own.
    pub reach: Arc<Reach>,
    pub component: Component,
    pub catalogue: Catalogue,
    pub ui: Option<Ui>,
    pub inbox: super::events::Inbox,
    offers: Mutex<Offers>,
}

impl Guest {
    pub fn loaded(&self) -> Option<&Loaded> {
        match &self.component {
            Component::Loaded(loaded) => Some(loaded),
            _ => None,
        }
    }

    pub fn is_unloaded(&self) -> bool {
        matches!(self.component, Component::Unloaded)
    }

    pub(in crate::registry) fn offers(&self) -> Offers {
        self.offers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(in crate::registry) fn set_offers(&self, offers: Offers) {
        *self.offers.lock().unwrap_or_else(PoisonError::into_inner) = offers;
    }

    pub fn needs(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.dependencies.iter().map(|d| d.id.clone()).collect();
        for provider in &self.providers {
            if !ids.contains(provider) {
                ids.push(provider.clone());
            }
        }
        ids
    }

    fn unloaded(id: &str, record: Approval) -> Self {
        Guest {
            id: id.to_owned(),
            name: id.to_owned(),
            version: String::new(),
            source: record.source,
            granted: Vec::new(),
            grant: Grant::default(),
            signer: None,
            requires: Vec::new(),
            providers: Vec::new(),
            dependencies: record.grant.dependencies,
            commands: Vec::new(),
            contributes: Contributes::default(),
            schedules: Vec::new(),
            optional: record.choice.optional,
            scoped: false,
            summary: None,
            has_icon: false,
            has_readme: false,
            entries: Entries::new(record.choice.entries),
            reach: Arc::default(),
            component: Component::Unloaded,
            catalogue: Catalogue::default(),
            ui: None,
            inbox: Default::default(),
            offers: Mutex::default(),
        }
    }
}

async fn read(
    dir: &Path,
    reader: fn(&Path) -> Result<Package, PackageError>,
) -> Result<Package, PluginError> {
    let dir = dir.to_owned();
    tokio::task::spawn_blocking(move || reader(&dir))
        .await
        .map_err(|error| PluginError::io(IoOp::Read, error))?
        .map_err(PluginError::from)
}

fn revoked(plugin: &str, version: &str, reason: &str) -> PluginError {
    TrustError::Revoked {
        plugin: plugin.to_owned(),
        version: version.to_owned(),
        reason: match reason.is_empty() {
            true => String::new(),
            false => format!(": {reason}"),
        },
    }
    .into()
}
