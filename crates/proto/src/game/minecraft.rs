use serde::{Deserialize, Serialize};

use crate::content::ContentKind;
use crate::daemon::Checksum;
use crate::entry::KeyRule;

/// A distribution (`vanilla`, `fabric`, …). Everything needed to render the
/// choice travels with it, so a front-end keeps no flavor table.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct Flavor {
    pub id: String,
    pub name: String,
    /// One English line from the provider; a front-end may prefer its own
    /// translation for a known id.
    pub summary: String,
    pub accepts: Vec<ContentKind>,
    /// What is still missing on this machine; empty when ready to use.
    pub requires: Vec<Requirement>,
}

/// Something a flavor needs that Hestia cannot install itself.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct Requirement {
    pub name: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ConfigEntry {
    pub key: String,
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    #[default]
    Java,
    Bedrock,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum VersionKind {
    #[default]
    Release,
    Snapshot,
    OldBeta,
    OldAlpha,
}

/// A game version a flavor can target.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct GameVersion {
    pub id: String,
    pub kind: VersionKind,
    pub stable: bool,
}

/// A downloadable file.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct Artifact {
    pub url: String,
    pub filename: String,
    pub size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checksum: Option<Checksum>,
    /// Named without a checksum on purpose: the host serves it generated on
    /// request. A plugin flavor's artifact may say so only from a host its
    /// manifest lists in `unhashed`.
    pub unhashed: bool,
}

/// Judged by position in a provider's newest-first list, never by parsing the
/// version strings. `None` when either version is not listed.
pub fn downgrade_between(versions: &[GameVersion], from: &str, to: &str) -> Option<bool> {
    let position = |id: &str| versions.iter().position(|v| v.id == id);
    Some(position(to)? > position(from)?)
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct FlavorsResult {
    pub editions: Vec<EditionCatalogue>,
}

/// One edition's slice of the catalogue. A flavor id is unique only within its
/// edition.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EditionCatalogue {
    pub edition: Edition,
    pub rules: Vec<KeyRule>,
    pub flavors: Vec<Flavor>,
    /// The `server.properties` key holding the name a server is listed under;
    /// absent for instances.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_key: Option<String>,
}

/// Where a provisioning job (server create, instance launch preparation) is.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ProvisionPhase {
    #[default]
    Resolving,
    Backup,
    Java,
    Server,
    Client,
    Libraries,
    Assets,
    Content,
    /// A modpack's `overrides/`.
    Overrides,
    /// Writing an export archive.
    Archive,
    /// Reading an imported archive.
    Extract,
}

/// Progress for a provisioning job. `current`/`total` are bytes for a
/// single-artifact phase and completed/total counts for `Libraries`/`Assets`;
/// a phase with unknown extent reports `0/0`. A batch of files fetched side by
/// side (a content install, a modpack) reports the bytes of the whole batch;
/// when a file's size is not known up front it counts files instead, as `item`
/// (1-based) of `items`. Both are zero otherwise.
///
/// A launch plans its downloads up front and reports `overallCurrent` of
/// `overallTotal` bytes across every phase; the pair only moves forward and
/// stays at its last value through a phase that has no bytes. `0/0` means the
/// job has no plan, and `current`/`total` are all there is.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ProvisionProgress {
    pub phase: ProvisionPhase,
    pub current: u64,
    pub total: u64,
    pub detail: String,
    pub item: u64,
    pub items: u64,
    pub overall_current: u64,
    pub overall_total: u64,
}

impl ProvisionProgress {
    /// Overall completion in `0.0..=1.0`. With `items` it counts finished items
    /// plus the current one's fraction, so a per-item reset never moves it back.
    /// The desktop mirrors this computation.
    pub fn ratio(&self) -> f64 {
        if self.overall_total > 0 {
            return (self.overall_current as f64 / self.overall_total as f64).clamp(0.0, 1.0);
        }
        let unit = if self.total > 0 {
            (self.current as f64 / self.total as f64).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.items > 0 {
            ((self.item.saturating_sub(1) as f64 + unit) / self.items as f64).clamp(0.0, 1.0)
        } else {
            unit
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn versions(ids: &[&str]) -> Vec<GameVersion> {
        ids.iter()
            .map(|id| GameVersion {
                id: id.to_string(),
                ..GameVersion::default()
            })
            .collect()
    }

    #[test]
    fn downgrade_follows_list_order() {
        let list = versions(&["1.21.1", "1.21", "1.20.4"]);
        assert_eq!(downgrade_between(&list, "1.20.4", "1.21.1"), Some(false));
        assert_eq!(downgrade_between(&list, "1.21.1", "1.20.4"), Some(true));
        assert_eq!(downgrade_between(&list, "1.21", "1.21"), Some(false));
    }

    #[test]
    fn a_planned_total_outranks_the_phase_extent() {
        let progress = ProvisionProgress {
            current: 1,
            total: 1,
            item: 3,
            items: 3,
            overall_current: 25,
            overall_total: 100,
            ..ProvisionProgress::default()
        };
        assert_eq!(progress.ratio(), 0.25);
    }
}
