// Every change to a guest runs under `Plugins::changes`, so installs, enables, disables and
// removals never interleave.
mod install;
mod lifecycle;
mod load;

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use proto::error::IoOp;
use proto::plugin::{Dependency, Grant, SignerInfo};

use super::providers::Offers;
use crate::commands::{CommandDecl, ScheduleDecl};
use crate::entries::Entries;
use crate::error::{PackageError, PluginError};
use crate::install::{Approval, Package, Source};
use crate::runtime::Loaded;
use crate::trust::TrustError;

const SECRETS: &str = "secrets";

// `loaded` is missing when its package could not be read or no longer derives what was approved.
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
    pub schedules: Vec<ScheduleDecl>,
    pub optional: Vec<String>,
    pub scoped: bool,
    pub has_icon: bool,
    pub entries: Entries,
    pub loaded: Option<Loaded>,
    pub inbox: super::events::Inbox,
    offers: Mutex<Offers>,
}

impl Guest {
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
            schedules: Vec::new(),
            optional: record.choice.optional,
            scoped: false,
            has_icon: false,
            entries: Entries::new(record.choice.entries),
            loaded: None,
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
