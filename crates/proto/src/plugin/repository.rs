use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::choice::Choice;
use super::grant::Inspection;
use super::registry::{PluginInfo, PluginTarget};
use super::update::{PluginRevoked, RepositoryFailure};
use crate::change::Scope;
use crate::contract::{Contract, Empty};

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct RepositoryInfo {
    pub id: String,
    pub url: String,
    /// SHA-256 of the pinned key, in hex.
    pub signer: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginRepoAddParams {
    pub id: String,
    /// The signed `index.json`; its signature is the same URL plus `.minisig`.
    pub url: String,
    /// The minisign public key every index must verify under.
    pub key: String,
}

pub struct PluginRepoList;
impl Contract for PluginRepoList {
    const CHANNEL: &'static str = "plugin.repo.list";
    type Params = Empty;
    type Result = Vec<RepositoryInfo>;
}

/// Fetches the index once, so a wrong key or URL fails here.
pub struct PluginRepoAdd;
impl Contract for PluginRepoAdd {
    const CHANNEL: &'static str = "plugin.repo.add";
    const TIMEOUT: Duration = Duration::from_secs(60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginRepoAddParams;
    type Result = RepositoryInfo;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct CatalogueEntry {
    pub repository: String,
    pub id: String,
    pub name: String,
    pub summary: String,
    /// SHA-256 of the author's key, in hex.
    pub author: String,
    /// The newest release that is not revoked.
    pub version: String,
    pub icon: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Catalogue {
    pub entries: Vec<CatalogueEntry>,
    pub revoked: Vec<PluginRevoked>,
    pub failed: Vec<RepositoryFailure>,
    /// Repositories answered from the stored index because they could not be fetched.
    pub stale: Vec<String>,
}

/// An installed version a fetched index revokes is disabled on the way, as in
/// `plugin.updates`; the handler publishes `changed` only then.
pub struct PluginRepoBrowse;
impl Contract for PluginRepoBrowse {
    const CHANNEL: &'static str = "plugin.repo.browse";
    const TIMEOUT: Duration = Duration::from_secs(5 * 60);
    type Params = Empty;
    type Result = Catalogue;
}

/// What it installed stays, but no longer updates.
pub struct PluginRepoRemove;
impl Contract for PluginRepoRemove {
    const CHANNEL: &'static str = "plugin.repo.remove";
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginTarget;
    type Result = Empty;
}

/// `version` absent means the newest unrevoked.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginReleaseParams {
    pub repository: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginInstallReleaseParams {
    pub release: PluginReleaseParams,
    pub approval_digest: String,
    pub choice: Choice,
}

/// Checked against the signed index; nothing is installed or run.
pub struct PluginInspectRelease;
impl Contract for PluginInspectRelease {
    const CHANNEL: &'static str = "plugin.release.inspect";
    const TIMEOUT: Duration = Duration::from_secs(5 * 60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginReleaseParams;
    type Result = Inspection;
}

/// Refused unless the release still derives the approved digest.
pub struct PluginInstallRelease;
impl Contract for PluginInstallRelease {
    const CHANNEL: &'static str = "plugin.release.install";
    const TIMEOUT: Duration = Duration::from_secs(5 * 60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginInstallReleaseParams;
    type Result = PluginInfo;
}
