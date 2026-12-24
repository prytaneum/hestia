use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::SyncKind;
use super::entry::{Agreed, Values};
use super::format::{Format, Options};
use super::merge::Merge;
use super::options::PackSelection;
use super::store::Store;
use crate::content::{
    Content, ContentError, ContentFile, ContentKind, Folder, InstallRequest, Target, base_name,
};
use crate::core::fs;
use crate::game::data_version;
use crate::instance::{InstanceError, Instances};

const FOLDER: Folder = Folder {
    kind: ContentKind::ResourcePack,
    world: None,
};
const DIRECTORY: &str = "resourcepacks/";
const SELECTED: &str = "on";
const UNSELECTED: &str = "off";

impl Instances {
    #[tracing::instrument(level = "debug", skip(self, content, client_jar))]
    pub async fn sync_packs(&self, id: Uuid, content: &Content, client_jar: Option<&Path>) -> bool {
        self.try_sync_packs(id, content, client_jar)
            .await
            .inspect_err(|error| tracing::warn!(%error, "resource pack sync skipped"))
            .is_ok()
    }

    async fn try_sync_packs(
        &self,
        id: Uuid,
        content: &Content,
        client_jar: Option<&Path>,
    ) -> Result<(), InstanceError> {
        let _guard = self.syncing_packs.lock().await;
        let store = Store::new(&self.db);
        let Some(shared) = store.shared(SyncKind::ResourcePacks).await? else {
            return Ok(());
        };
        let participation = store.participation(id, SyncKind::ResourcePacks).await?;
        if participation.excluded || self.running(id).await.is_some() {
            return Ok(());
        }

        let root = self.paths.instance(id);
        let mut packs = self.own_packs(id, content).await?;
        let mut local = values(&packs, &self.pack_selection(&root).await?);
        if let Some(agreed) = &participation.agreed
            && !content
                .recognized_all(&FOLDER.resolve(id, &root).await?)
                .await?
        {
            for (key, value) in agreed {
                if let Some(value) = value
                    && !packs.contains_key(key)
                {
                    local.push((key.clone(), value.clone()));
                }
            }
        }
        let known: HashSet<String> = local.iter().map(|(key, _)| key.clone()).collect();
        let mut merged = Merge {
            agreed: participation.agreed.as_ref(),
            shared,
            local,
            edited_at: edited_at(&root).await,
            removable: true,
        }
        .settle();

        let missing: Vec<String> = merged
            .local
            .iter()
            .map(|(key, _)| key.clone())
            .filter(|key| !known.contains(key))
            .collect();
        if !missing.is_empty() {
            self.install_packs(
                id,
                content,
                missing,
                participation.agreed.as_ref(),
                &mut merged.agreed,
            )
            .await?;
            packs = self.own_packs(id, content).await?;
        }
        self.apply_selection(id, &root, content, &packs, &merged.local, client_jar)
            .await?;
        store
            .settle(id, SyncKind::ResourcePacks, &merged.shared, &merged.agreed)
            .await
    }

    pub(super) async fn pack_values(
        &self,
        id: Uuid,
        content: &Content,
    ) -> Result<Values, InstanceError> {
        let packs = self.own_packs(id, content).await?;
        let selection = self.pack_selection(&self.paths.instance(id)).await?;
        Ok(values(&packs, &selection))
    }

    async fn own_packs(
        &self,
        id: Uuid,
        content: &Content,
    ) -> Result<HashMap<String, ContentFile>, InstanceError> {
        let bundled: HashSet<String> = self
            .pack(id)
            .await?
            .map(|pack| pack.files)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|path| path.strip_prefix(DIRECTORY).map(str::to_owned))
            .collect();
        Ok(content
            .list(&FOLDER.resolve(id, &self.paths.instance(id)).await?)
            .await?
            .into_iter()
            .filter(|file| !bundled.contains(base_name(&file.file_name)))
            .filter_map(|file| {
                let source = file.sources.first()?;
                Some((format!("{}/{}", source.provider, source.project_id), file))
            })
            .collect())
    }

    async fn install_packs(
        &self,
        id: Uuid,
        content: &Content,
        missing: Vec<String>,
        before: Option<&Agreed>,
        agreed: &mut Agreed,
    ) -> Result<(), InstanceError> {
        let instance = self.get(id).await?;
        let root = self.paths.instance(id);
        let location = FOLDER.resolve(id, &root).await?;
        let target = Target::instance(instance.game_version, instance.loader);
        let mut reachable = true;
        for key in missing {
            let unavailable = before.is_some_and(|before| matches!(before.get(&key), Some(None)));
            let Some(request) = request(&key).filter(|_| !unavailable) else {
                agreed.insert(key, None);
                continue;
            };
            if !reachable {
                agreed.remove(&key);
                continue;
            }
            match content
                .install(&location, &target, &request, |_| {}, |_| {})
                .await
            {
                Ok(_) => tracing::info!(key, "synced resource pack installed"),
                Err(
                    ContentError::NoCompatibleVersion { .. }
                    | ContentError::DistributionBlocked { .. }
                    | ContentError::Unsupported { .. },
                ) => {
                    tracing::debug!(key, "resource pack is not available for this instance");
                    agreed.insert(key, None);
                }
                Err(error) => {
                    tracing::warn!(key, %error, "failed to install synced resource pack");
                    reachable = false;
                    agreed.remove(&key);
                }
            }
        }
        Ok(())
    }

    async fn apply_selection(
        &self,
        id: Uuid,
        root: &Path,
        content: &Content,
        packs: &HashMap<String, ContentFile>,
        wanted: &Values,
        client_jar: Option<&Path>,
    ) -> Result<(), InstanceError> {
        let wanted: HashMap<&str, bool> = wanted
            .iter()
            .map(|(key, value)| (key.as_str(), value == SELECTED))
            .collect();
        let location = FOLDER.resolve(id, root).await?;
        let mut changes = Vec::new();
        for (key, file) in packs {
            let selected = wanted.get(key.as_str()).copied();
            match selected {
                Some(true) if !file.enabled => {
                    content.toggle(&location, &file.file_name, true).await?;
                }
                None => content.remove(&location, &file.file_name).await?,
                Some(_) => {}
            }
            changes.push((base_name(&file.file_name), selected.unwrap_or_default()));
        }

        let _guard = self.syncing.lock().await;
        let path = options_path(root);
        let options = match (read(&path).await?, client_jar) {
            (Some(options), _) => options,
            (None, Some(jar)) => {
                String::from_utf8_lossy(&Options.blank(data_version(jar).await)).into_owned()
            }
            (None, None) => return Ok(()),
        };
        let mut selection = PackSelection::parse(&options);
        let mut changed = false;
        for (name, selected) in changes {
            if selection.contains(name) != selected {
                selection.set(name, selected);
                changed = true;
            }
        }
        if changed {
            let written = selection
                .write(&options)
                .map_err(|error| InstanceError::Internal(error.to_string()))?;
            fs::write_atomic(&path, written.as_bytes())
                .await
                .map_err(InstanceError::io(&path))?;
        }
        Ok(())
    }

    async fn pack_selection(&self, root: &Path) -> Result<PackSelection, InstanceError> {
        Ok(PackSelection::parse(
            &read(&options_path(root)).await?.unwrap_or_default(),
        ))
    }
}

fn values(packs: &HashMap<String, ContentFile>, selection: &PackSelection) -> Values {
    packs
        .iter()
        .map(|(key, file)| {
            let selected = file.enabled && selection.contains(&file.file_name);
            let value = if selected { SELECTED } else { UNSELECTED };
            (key.clone(), value.to_owned())
        })
        .collect()
}

fn request(key: &str) -> Option<InstallRequest> {
    let (provider, project_id) = key.split_once('/')?;
    Some(InstallRequest {
        provider: provider.parse().ok()?,
        project_id: project_id.to_owned(),
        version_id: None,
    })
}

fn options_path(root: &Path) -> PathBuf {
    root.join(Options.file())
}

async fn read(path: &Path) -> Result<Option<String>, InstanceError> {
    match tokio::fs::read_to_string(path).await {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(InstanceError::io(path)(error)),
    }
}

async fn edited_at(root: &Path) -> DateTime<Utc> {
    let mut latest = SystemTime::UNIX_EPOCH;
    for path in [options_path(root), root.join(DIRECTORY)] {
        if let Ok(modified) = tokio::fs::metadata(&path)
            .await
            .and_then(|metadata| metadata.modified())
        {
            latest = latest.max(modified);
        }
    }
    latest.into()
}
