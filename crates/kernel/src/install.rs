use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use common::schema::{self, Document};
use proto::error::IoOp;
use proto::plugin::{Choice, Grant, PluginSource};
use serde::{Deserialize, Serialize};

use crate::bundle::{Bundle, Catalogue, DEFAULT_ENTRY};
use crate::contribute;
use crate::error::{PackageError, PluginError};
use crate::icon::{Icon, FILE_NAMES};
use crate::manifest::{Manifest, ManifestError, COMPONENT_MAX, MANIFEST_MAX};
use crate::readme::{Readme, FILE_NAME as README};
use crate::shape::Shape;
use crate::trust::{same_key, Repository};

mod ui;

const MANIFEST: &str = "plugin.toml";
const COMPONENT: &str = "plugin.wasm";
const STAGING: &str = ".staging";
const PREVIOUS: &str = ".previous";

pub(crate) struct Package {
    pub manifest: Manifest,
    pub manifest_bytes: Vec<u8>,
    pub wasm: Option<Vec<u8>>,
    pub icon: Option<Icon>,
    pub readme: Option<Readme>,
    pub bundle: Bundle,
    pub ui_entry: Option<String>,
    pub catalogue: Catalogue,
    pub shape: Shape,
}

fn parse(manifest_bytes: &[u8]) -> Result<Manifest, PackageError> {
    let text = std::str::from_utf8(manifest_bytes).map_err(|_| PackageError::NotUtf8)?;
    Ok(Manifest::parse(text)?)
}

impl Package {
    pub fn read(dir: &Path) -> Result<Self, PackageError> {
        let manifest_bytes = read_bounded(&dir.join(MANIFEST), MANIFEST_MAX)?;
        let manifest = parse(&manifest_bytes)?;
        let icon = Icon::project(dir, &manifest)?;
        let readme = Readme::project(dir, &manifest)?;
        Package::new(
            manifest_bytes,
            read_component(dir)?,
            icon,
            readme,
            Bundle::read_dir(dir)?,
        )
    }

    pub fn installed(dir: &Path) -> Result<Self, PackageError> {
        Package::new(
            read_bounded(&dir.join(MANIFEST), MANIFEST_MAX)?,
            read_component(dir)?,
            Icon::installed(dir)?,
            Readme::installed(dir)?,
            Bundle::read_dir(dir)?,
        )
    }

    pub fn new(
        manifest_bytes: Vec<u8>,
        wasm: Option<Vec<u8>>,
        icon: Option<Icon>,
        readme: Option<Readme>,
        bundle: Bundle,
    ) -> Result<Self, PackageError> {
        let manifest = parse(&manifest_bytes)?;
        Icon::agree(&manifest, icon.as_ref())?;
        Readme::agree(&manifest, readme.as_ref())?;
        let component = wasm.as_deref().map(Shape::read).transpose()?;
        let module = bundle.module()?;
        if component.is_none() && module.is_none() {
            return Err(PackageError::Empty);
        }
        contribute::served(&manifest.contributes, module.as_ref(), component.is_some())
            .map_err(ManifestError::Contribution)?;
        let catalogue = bundle.catalogue(&manifest.default_locale)?;
        let mut shape = Shape::default();
        if let Some(module) = &module {
            module.agree(manifest.api.as_deref(), component.as_ref())?;
            shape = module.shape();
        }
        if let Some(component) = component {
            shape.imports.extend(component.imports);
            shape.exports.extend(component.exports);
        }
        let ui_entry = (module.is_some() || manifest.ui_entry.is_some())
            .then(|| {
                let entry = manifest.ui_entry.as_deref().unwrap_or(DEFAULT_ENTRY);
                let served = module.is_some()
                    && bundle
                        .get(entry)
                        .is_some_and(|bytes| std::str::from_utf8(bytes).is_ok());
                match served {
                    true => Ok(entry.to_owned()),
                    false => Err(PackageError::UiEntry(entry.to_owned())),
                }
            })
            .transpose()?;
        Ok(Package {
            manifest,
            manifest_bytes,
            wasm,
            icon,
            readme,
            bundle,
            ui_entry,
            catalogue,
            shape,
        })
    }
}

fn read_component(dir: &Path) -> Result<Option<Vec<u8>>, PackageError> {
    match dir.join(COMPONENT).symlink_metadata() {
        Ok(_) => read_bounded(&dir.join(COMPONENT), COMPONENT_MAX).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PackageError::Unreadable {
            file: dir.join(COMPONENT).display().to_string(),
            detail: error.to_string(),
        }),
    }
}

fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>, PackageError> {
    let file = path.display().to_string();
    let unreadable = |error: std::io::Error| PackageError::Unreadable {
        file: file.clone(),
        detail: error.to_string(),
    };
    let Some(bytes) = common::fsys::read_regular(path, max).map_err(unreadable)? else {
        return Err(PackageError::NotAFile(file));
    };
    if bytes.len() as u64 > max {
        return Err(PackageError::TooLarge { file, max });
    }
    Ok(bytes)
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Source {
    #[default]
    Dev,
    Repository {
        repository: String,
        repository_key: String,
        author: String,
    },
}

impl Source {
    pub fn signer(&self) -> Option<(&str, &str)> {
        match self {
            Source::Dev => None,
            Source::Repository {
                repository, author, ..
            } => Some((repository, author)),
        }
    }

    pub fn vouched_by(&self, repository: &Repository) -> bool {
        matches!(self, Source::Repository { repository: id, repository_key, .. }
            if *id == repository.id && same_key(repository_key, &repository.key))
    }

    pub fn public(&self) -> PluginSource {
        match self {
            Source::Dev => PluginSource::Dev,
            Source::Repository { .. } => PluginSource::Repository,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Approval {
    pub digest: String,
    pub grant: Grant,
    pub choice: Choice,
    pub source: Source,
    pub revoked: Option<String>,
}

impl Document for Approval {
    const NAME: &'static str = "approval.json";
}

#[derive(Clone)]
pub(crate) struct Store {
    root: PathBuf,
    data: PathBuf,
    amending: Arc<Mutex<()>>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Pending {
    plugin: String,
    digest: String,
    members: Vec<String>,
}

impl Document for Pending {
    const NAME: &'static str = "pending.json";
}

pub fn sandbox_root(data_home: &Path) -> PathBuf {
    data_home.join("sandbox")
}

impl Store {
    pub fn new(data_home: &Path) -> Self {
        Store {
            root: data_home.join("plugins"),
            data: sandbox_root(data_home),
            amending: Arc::default(),
        }
    }

    pub fn dir(&self, id: &str) -> PathBuf {
        self.root.join(id)
    }

    pub fn begin(
        &self,
        plugin: &str,
        digest: &str,
        members: Vec<String>,
    ) -> Result<(), PluginError> {
        let pending = Pending {
            plugin: plugin.to_owned(),
            digest: digest.to_owned(),
            members,
        };
        schema::save_private(&self.root.join(Pending::NAME), &pending).map_err(PluginError::Save)
    }

    pub fn finish(&self) {
        match common::fsys::remove_file(self.root.join(Pending::NAME)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                tracing::error!(%error, "cannot clear the record of an install plan");
            }
            _ => {}
        }
    }

    pub fn recover(&self) {
        let Some(plan) = schema::load::<Pending>(&self.root.join(Pending::NAME)) else {
            return;
        };
        let finished = crate::id::is_valid(&plan.plugin)
            && self
                .record(&plan.plugin)
                .is_some_and(|record| record.digest == plan.digest);
        if !finished {
            let mut clean = true;
            for id in plan.members.iter().filter(|id| crate::id::is_valid(id)) {
                tracing::warn!(
                    plugin = id,
                    "an install never finished; removing what it brought"
                );
                if let Err(error) = self.discard(id) {
                    tracing::warn!(plugin = id, %error, "cannot remove it");
                    clean = false;
                }
            }
            if !clean {
                return;
            }
        }
        self.finish();
    }

    pub fn discard(&self, id: &str) -> Result<(), PluginError> {
        self.remove(id)?;
        match common::fsys::remove_dir_all(self.data.join(id)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(PluginError::io(IoOp::Remove, error))
            }
            _ => Ok(()),
        }
    }

    pub fn ids(&self) -> Vec<String> {
        let names: Vec<String> = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        let mut ids = BTreeSet::new();
        for name in names {
            if name.ends_with(STAGING) {
                if let Err(error) = common::fsys::remove_dir_all(self.root.join(&name)) {
                    tracing::warn!(dir = name, %error, "cannot reclaim plugin staging");
                }
            } else if let Some(id) = name.strip_suffix(PREVIOUS) {
                if !crate::id::is_valid(id) {
                    tracing::warn!(dir = name, "ignoring a directory that is no plugin's");
                    continue;
                }
                tracing::warn!(
                    plugin = id,
                    "an update never finished; restoring the version it replaced"
                );
                match self.rollback(id) {
                    Ok(()) => {
                        ids.insert(id.to_owned());
                    }
                    Err(error) => {
                        tracing::warn!(plugin = id, %error, "cannot restore the previous version");
                    }
                }
            } else if crate::id::is_valid(&name) {
                ids.insert(name);
            }
        }
        ids.into_iter().collect()
    }

    pub fn record(&self, id: &str) -> Option<Approval> {
        schema::load::<Approval>(&self.dir(id).join(Approval::NAME))
    }

    pub fn read_record(&self, id: &str) -> Result<Approval, PluginError> {
        let read = |error: &dyn std::fmt::Display| PluginError::io(IoOp::Read, error);
        let text = std::fs::read_to_string(self.dir(id).join(Approval::NAME))
            .map_err(|error| read(&error))?;
        let value = serde_json::from_str(&text).map_err(|error| read(&error))?;
        schema::decode(value).map_err(|error| read(&error))
    }

    /// Read under the lock an update swaps the directory with, so it never sees half of each.
    pub fn read_bundle(&self, id: &str) -> Result<Bundle, PackageError> {
        let _held = self.amending.lock().unwrap_or_else(|e| e.into_inner());
        Ok(Bundle::read_dir(&self.dir(id))?)
    }

    pub fn save(&self, package: &Package, record: &Approval) -> Result<(), PluginError> {
        let staging = self.stage(package, record)?;
        common::fsys::rename(&staging, self.dir(&package.manifest.id))
            .map_err(|e| PluginError::io(IoOp::Move, e))
    }

    pub fn swap(
        &self,
        package: &Package,
        record: impl FnOnce() -> Approval,
    ) -> Result<(), PluginError> {
        let _held = self.amending.lock().unwrap_or_else(|e| e.into_inner());
        let record = record();
        let id = &package.manifest.id;
        let (current, previous) = (self.dir(id), self.root.join(format!("{id}{PREVIOUS}")));
        let staging = self.stage(package, &record)?;
        let _ = common::fsys::remove_dir_all(&previous);
        common::fsys::rename(&current, &previous).map_err(|e| PluginError::io(IoOp::Move, e))?;
        common::fsys::rename(&staging, &current).map_err(|error| {
            let _ = common::fsys::rename(&previous, &current);
            PluginError::io(IoOp::Move, error)
        })
    }

    pub fn commit(&self, id: &str) {
        let previous = self.root.join(format!("{id}{PREVIOUS}"));
        if !previous.exists() {
            return;
        }
        let doomed = self.root.join(format!("{id}{STAGING}"));
        let _ = common::fsys::remove_dir_all(&doomed);
        if let Err(error) = common::fsys::rename(&previous, &doomed) {
            tracing::error!(plugin = id, %error, "cannot discard the previous version");
            return;
        }
        if let Err(error) = common::fsys::remove_dir_all(&doomed) {
            tracing::warn!(plugin = id, %error, "cannot delete the previous version");
        }
    }

    pub fn rollback(&self, id: &str) -> Result<(), PluginError> {
        let _held = self.amending.lock().unwrap_or_else(|e| e.into_inner());
        let previous = self.root.join(format!("{id}{PREVIOUS}"));
        let _ = common::fsys::remove_dir_all(self.dir(id));
        common::fsys::rename(&previous, self.dir(id)).map_err(|e| PluginError::io(IoOp::Move, e))
    }

    pub fn amend(&self, id: &str, change: impl FnOnce(&mut Approval)) -> Result<(), PluginError> {
        let _held = self.amending.lock().unwrap_or_else(|e| e.into_inner());
        let mut record = self
            .record(id)
            .ok_or_else(|| PluginError::NotFound(id.to_owned()))?;
        change(&mut record);
        schema::save(&self.dir(id).join(Approval::NAME), &record).map_err(PluginError::Save)
    }

    fn stage(&self, package: &Package, record: &Approval) -> Result<PathBuf, PluginError> {
        let id = &package.manifest.id;
        let staging = self.root.join(format!("{id}{STAGING}"));
        let _ = common::fsys::remove_dir_all(&staging);
        common::fsys::create_private_dir(&staging).map_err(|e| PluginError::io(IoOp::Create, e))?;
        let write = |name: &str, bytes: &[u8]| {
            std::fs::write(staging.join(name), bytes).map_err(|e| PluginError::io(IoOp::Write, e))
        };
        write(MANIFEST, &package.manifest_bytes)?;
        if let Some(wasm) = &package.wasm {
            write(COMPONENT, wasm)?;
        }
        if let Some(icon) = &package.icon {
            write(icon.file_name(), icon.bytes())?;
        }
        if let Some(readme) = &package.readme {
            write(README, readme.bytes())?;
        }
        for (name, bytes) in package.bundle.members() {
            let path = staging.join(name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| PluginError::io(IoOp::Create, e))?;
            }
            std::fs::write(path, bytes).map_err(|e| PluginError::io(IoOp::Write, e))?;
        }
        schema::save(&staging.join(Approval::NAME), record).map_err(PluginError::Save)?;
        self.carry_state(id, &staging)?;
        Ok(staging)
    }

    fn carry_state(&self, id: &str, staging: &Path) -> Result<(), PluginError> {
        let Ok(entries) = std::fs::read_dir(self.dir(id)) else {
            return Ok(());
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            if [MANIFEST, COMPONENT, README, Approval::NAME]
                .iter()
                .chain(&FILE_NAMES)
                .any(|own| name == *own)
                || !entry.file_type().is_ok_and(|kind| kind.is_file())
            {
                continue;
            }
            std::fs::copy(entry.path(), staging.join(&name))
                .map_err(|e| PluginError::io(IoOp::Write, e))?;
        }
        Ok(())
    }

    pub fn remove(&self, id: &str) -> Result<(), PluginError> {
        let _held = self.amending.lock().unwrap_or_else(|e| e.into_inner());
        self.commit(id);
        match common::fsys::remove_dir_all(self.dir(id)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(PluginError::io(IoOp::Remove, error))
            }
            _ => Ok(()),
        }
    }
}
