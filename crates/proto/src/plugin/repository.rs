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

/// The URL of a signed `index.json`, whose signature is the same URL plus `.minisig`. A
/// `#key=<minisign public key>` fragment, as a publisher shares it, is the key the index must
/// name; without it the key is the one the index names, trusted on first use.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginRepoLink {
    pub link: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct RepositoryPreview {
    /// The id the signed index names.
    pub id: String,
    /// The link without its key.
    pub url: String,
    /// SHA-256 of the key the index verifies under, in hex.
    pub signer: String,
    /// The link carried the key, so it did not come from the repository's own host.
    pub verified: bool,
    pub plugins: u32,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginRepoAddParams {
    pub link: String,
    /// The `signer` of the preview the user accepted; a repository that now verifies under
    /// another key is refused.
    pub signer: String,
}

pub struct PluginRepoList;
impl Contract for PluginRepoList {
    const CHANNEL: &'static str = "plugin.repo.list";
    type Params = Empty;
    type Result = Vec<RepositoryInfo>;
}

/// Fetches and verifies the index; nothing is added.
pub struct PluginRepoInspect;
impl Contract for PluginRepoInspect {
    const CHANNEL: &'static str = "plugin.repo.inspect";
    const TIMEOUT: Duration = Duration::from_secs(60);
    type Params = PluginRepoLink;
    type Result = RepositoryPreview;
}

/// Fetches the index again and pins the key it verified under.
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
    pub readme: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginListingTarget {
    pub repository: String,
    pub id: String,
}

/// The readme the signed index lists for the newest release, held to its digest.
pub struct PluginListingReadme;
impl Contract for PluginListingReadme {
    const CHANNEL: &'static str = "plugin.listing.readme";
    const TIMEOUT: Duration = Duration::from_secs(60);
    type Params = PluginListingTarget;
    type Result = super::PluginReadme;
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
