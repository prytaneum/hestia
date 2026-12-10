//! `instance <name> export` and `instance import`.
//!
//! Paths are made absolute here: the daemon does not share this working
//! directory and refuses a relative one.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use client::proto::instance::{ArchiveInfo, ExportFormat, ExportFormatInfo, ImportFormat};
use client::Client;

use super::entry;
use crate::ui::{self, ProvisionReporter, View};

/// An empty destination lets the daemon file it under its own `exports/`.
pub(super) async fn export(
    client: &Client,
    instance: String,
    format: Option<String>,
    output: Option<PathBuf>,
    exclude: Vec<String>,
) -> Result<()> {
    let info = entry::require(client, &instance).await?;
    let format = pick_format(client, format.as_deref()).await?;
    let destination = match output {
        Some(path) => absolute(&path)?.to_string_lossy().into_owned(),
        None => String::new(),
    };

    let exported = ProvisionReporter::run(None, async |on_progress| {
        client
            .transfer()
            .export(&info.id, format, &destination, exclude, on_progress)
            .await
    })
    .await?;

    ui::show(View::line(format!(
        "exported '{}' to {} ({} file(s), {})",
        info.name,
        exported.path,
        exported.files,
        ui::human_bytes(exported.size_bytes)
    )))?;
    ui::show_warnings(&exported.warnings)
}

pub(super) async fn import(client: &Client, path: PathBuf, name: Option<String>) -> Result<()> {
    let path = absolute(&path)?;
    if !path.is_file() {
        bail!("no file at {}", path.display());
    }
    let path = path.to_string_lossy().into_owned();

    let archive = client.transfer().inspect(&path).await?;
    ui::show(View::line(describe(&archive)))?;
    let name = pick_name(&archive, name)?;

    let imported = ProvisionReporter::run(None, async |on_progress| {
        client.transfer().import(&path, &name, on_progress).await
    })
    .await?;

    ui::show(View::line(format!(
        "imported '{}' ({} {})",
        imported.instance.name, imported.instance.flavor, imported.instance.game_version
    )))?;
    if !imported.failures.is_empty() {
        ui::show(View::table(
            "Not installed",
            ["ITEM", "REASON"],
            imported
                .failures
                .iter()
                .map(|f| vec![f.title.clone(), f.error.to_string()])
                .collect(),
        ))?;
    }
    ui::show_warnings(&imported.warnings)
}

/// The requested name, else the archive's own, prompted for when it is taken.
fn pick_name(archive: &ArchiveInfo, requested: Option<String>) -> Result<String> {
    if let Some(name) = requested {
        return Ok(name);
    }
    if !archive.name_taken {
        return Ok(archive.name.clone());
    }
    let suggestion = format!("{} (imported)", archive.name);
    let answer = ui::input(
        &format!("'{}' already exists — name the import", archive.name),
        &suggestion,
    )?;
    match answer.trim().is_empty() {
        true => Ok(suggestion),
        false => Ok(answer.trim().to_string()),
    }
}

fn describe(archive: &ArchiveInfo) -> String {
    let loader = match archive.loader.is_empty() {
        true => "vanilla".to_string(),
        false => format!("{} {}", archive.loader, archive.loader_version),
    };
    format!(
        "{} archive: '{}' — {} {}",
        source_of(&archive.format),
        archive.name,
        loader,
        archive.game_version
    )
}

fn source_of(format: &ImportFormat) -> &str {
    match format {
        ImportFormat::Hestia => "hestia",
        ImportFormat::Provider(provider) => &provider.name,
    }
}

/// The format `value` names by id, extension or name, among those the daemon
/// offers — a plugin's formats are known to the daemon alone.
async fn pick_format(client: &Client, value: Option<&str>) -> Result<ExportFormat> {
    let Some(value) = value else {
        return Ok(ExportFormat::default());
    };
    let wanted = value.to_ascii_lowercase();
    let offered = client.transfer().export_formats().await?;
    let named = |info: &&ExportFormatInfo| {
        let name = match &info.format {
            ExportFormat::Hestia => "hestia",
            ExportFormat::Provider(provider) => provider.name.as_str(),
        };
        [info.format.id(), info.extension.as_str(), name]
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(&wanted))
    };
    match offered.iter().find(named) {
        Some(info) => Ok(info.format.clone()),
        None => {
            let ids: Vec<&str> = offered.iter().map(|info| info.format.id()).collect();
            anyhow::bail!("unknown export format '{value}' ({})", ids.join(", "))
        }
    }
}

fn absolute(path: &Path) -> Result<PathBuf> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let cwd = std::env::current_dir().context("cannot read the working directory")?;
    Ok(cwd.join(path))
}
