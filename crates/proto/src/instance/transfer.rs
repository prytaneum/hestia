//! Instance export and import. Import detects the format from a marker file
//! inside the archive; the caller never declares it.

use serde::{Deserialize, Serialize};

use crate::content::{ContentFailure, Provider};
use crate::game::ProvisionProgress;
use crate::instance::InstanceInfo;
use crate::warning::WarningInfo;
use crate::wire::{Contract, Empty, Job, JobStarted};

/// What an export writes. `Hestia` carries the record, files and local content,
/// and downloads tracked content again on import; a `Provider` format carries
/// only what it can express. A request names a provider by its `id`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    #[default]
    Hestia,
    Provider(Provider),
}

impl ExportFormat {
    pub fn id(&self) -> &str {
        match self {
            ExportFormat::Hestia => "hestia",
            ExportFormat::Provider(provider) => &provider.id,
        }
    }
}

/// An export format the daemon offers, and the extension its archive is given.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct ExportFormatInfo {
    pub format: ExportFormat,
    pub extension: String,
}

/// What an archive turned out to be, whatever its extension says.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ImportFormat {
    /// hestia's own export (`hestia.instance.json`).
    #[default]
    Hestia,
    /// A format a pack provider reads.
    Provider(Provider),
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceExportParams {
    /// Instance name or id.
    pub instance: String,
    pub format: ExportFormat,
    /// Absolute, daemon-local destination file. Empty writes into the data
    /// home's `exports/` under a generated name.
    pub destination: String,
    /// Extra entry-relative paths to leave out, on top of the regenerable and
    /// transient ones an export always skips.
    pub exclude: Vec<String>,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceImportParams {
    /// An absolute, daemon-local archive path.
    pub path: String,
    /// Display name for the new instance; empty takes the archive's own.
    pub name: String,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

/// What an archive says about itself, read without importing it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ArchiveInfo {
    pub format: ImportFormat,
    /// The instance/pack name the archive carries; empty when it names none.
    pub name: String,
    pub game_version: String,
    /// The loader the archive pins, empty for vanilla.
    pub loader: String,
    pub loader_version: String,
    /// An import under this name would be refused.
    pub name_taken: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ArchiveRef {
    pub path: String,
}

/// One node of what an export would carry. The tree stops a few levels down; a
/// directory there is a leaf carrying the total of everything inside it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ArchiveEntry {
    /// Entry-relative path — what `InstanceExportParams::exclude` takes.
    pub path: String,
    /// The last segment, for display.
    pub name: String,
    pub directory: bool,
    /// What the export would carry of it.
    pub size_bytes: u64,
    /// A tracked item the archive names instead of carrying: it adds nothing
    /// to `size_bytes` and is downloaded again on import.
    pub referenced: bool,
}

pub struct InstanceExportFormats;
impl Contract for InstanceExportFormats {
    const CHANNEL: &'static str = "instance.export.formats";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = Empty;
    type Result = Vec<ExportFormatInfo>;
}

/// A job. A cancel leaves nothing behind: the archive is written to a `.part`
/// and renamed.
pub struct InstanceExport;
impl Contract for InstanceExport {
    const CHANNEL: &'static str = "instance.export";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = InstanceExportParams;
    type Result = JobStarted;
}

impl Job for InstanceExport {
    type Progress = ProvisionProgress;
    type Done = ExportDone;
}

/// Sorted by path, so a caller can build the tree in one pass.
pub struct InstanceExportContents;
impl Contract for InstanceExportContents {
    const CHANNEL: &'static str = "instance.export.contents";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = crate::instance::InstanceRef;
    type Result = Vec<ArchiveEntry>;
}

/// A job. A cancel removes the half-built instance.
pub struct InstanceImport;
impl Contract for InstanceImport {
    const CHANNEL: &'static str = "instance.import";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = InstanceImportParams;
    type Result = JobStarted;
}

impl Job for InstanceImport {
    type Progress = ProvisionProgress;
    type Done = ImportDone;
}

pub struct InstanceImportInspect;
impl Contract for InstanceImportInspect {
    const CHANNEL: &'static str = "instance.import.inspect";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = ArchiveRef;
    type Result = ArchiveInfo;
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct ExportDone {
    /// Where the archive was written.
    pub path: String,
    pub size_bytes: u64,
    pub files: u64,
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct ImportDone {
    pub format: ImportFormat,
    pub instance: InstanceInfo,
    /// Content that could not be installed; the rest of the instance landed.
    #[serde(default)]
    pub failures: Vec<ContentFailure>,
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
}
