//! Modpacks: install one into a new or existing entry, move it to another
//! published version, read which pack an entry runs, and take it back out.
//!
//! The install and update verbs are jobs — a pack is a hundred downloads and a
//! game directory rewrite — so they settle on a done event, which carries the
//! entry the pack landed in. That id is the
//! only way a caller learns which entry a *creating* install just made.

use ipc::errors::IpcError;
use proto::error::EntryTarget;
use proto::minecraft::ProvisionProgress;
use proto::modpack::{
    EntryModpackCheckParams, EntryModpackFileParams, EntryModpackRemoveParams,
    EntryModpackStatusParams, EntryModpackUpdateParams, InstalledModpack,
    InstanceModpackCheckUpdate, InstanceModpackInstall, InstanceModpackInstallParams,
    InstanceModpackPreviewUpdate, InstanceModpackRemove, InstanceModpackStatus,
    InstanceModpackUpdate, ModpackDone, ModpackFilePreview, ModpackMove, ModpackRef,
    ModpackRemoveResult, ModpackTarget, ModpackUpdate, ServerModpackCheckUpdate,
    ServerModpackInstall, ServerModpackInstallParams, ServerModpackPreviewUpdate,
    ServerModpackRemove, ServerModpackStatus, ServerModpackUpdate,
};

use crate::session::{job_id, Session};

pub struct Modpack<'a> {
    pub(crate) session: &'a Session,
}

impl Modpack<'_> {
    /// Install a pack into a new or existing instance.
    pub async fn install_instance(
        &self,
        pack: ModpackRef,
        target: ModpackTarget,
        on_progress: impl Fn(&ProvisionProgress) + Send + Sync + 'static,
    ) -> Result<ModpackDone, IpcError> {
        let id = job_id("instance-modpack-install");
        let params = InstanceModpackInstallParams {
            pack,
            target,
            id: id.clone(),
        };
        self.session
            .run_job::<InstanceModpackInstall>(&id, &params, on_progress)
            .await
    }

    /// Install a pack into a new or existing server. `eula` is required when the
    /// target creates one.
    pub async fn install_server(
        &self,
        pack: ModpackRef,
        target: ModpackTarget,
        eula: bool,
        port: Option<u16>,
        on_progress: impl Fn(&ProvisionProgress) + Send + Sync + 'static,
    ) -> Result<ModpackDone, IpcError> {
        let id = job_id("server-modpack-install");
        let params = ServerModpackInstallParams {
            pack,
            target,
            eula,
            port,
            id: id.clone(),
        };
        self.session
            .run_job::<ServerModpackInstall>(&id, &params, on_progress)
            .await
    }

    /// Move an entry's pack to another published version (empty takes the
    /// newest) or to a pack file. A pack update carries the game version with
    /// it, so an older one needs `allow_downgrade`.
    pub async fn update(
        &self,
        target: &EntryTarget,
        to: ModpackMove,
        on_progress: impl Fn(&ProvisionProgress) + Send + Sync + 'static,
    ) -> Result<ModpackDone, IpcError> {
        let id = job_id("modpack-update");
        let params = EntryModpackUpdateParams {
            target: target.clone(),
            to,
            id: id.clone(),
        };
        self.session
            .run_job_for::<ServerModpackUpdate, InstanceModpackUpdate>(
                target.kind,
                &id,
                &params,
                on_progress,
            )
            .await
    }

    /// What updating an entry's pack from the file at `path` would do.
    pub async fn preview_update(
        &self,
        target: &EntryTarget,
        path: &str,
    ) -> Result<ModpackFilePreview, IpcError> {
        let params = EntryModpackFileParams {
            target: target.clone(),
            path: path.to_string(),
        };
        self.session
            .call_for::<ServerModpackPreviewUpdate, InstanceModpackPreviewUpdate>(
                target.kind,
                &params,
            )
            .await
    }

    /// The pack an entry runs, or `None` when it was not built from one.
    pub async fn status(&self, target: &EntryTarget) -> Result<Option<InstalledModpack>, IpcError> {
        let params = EntryModpackStatusParams {
            target: target.clone(),
        };
        Ok(self
            .session
            .call_for::<ServerModpackStatus, InstanceModpackStatus>(target.kind, &params)
            .await?
            .pack)
    }

    /// Whether the entry's pack has a newer published version. `None` when
    /// there is nothing to check — no pack, or one imported from a file.
    pub async fn check_update(
        &self,
        target: &EntryTarget,
        game_version: &str,
    ) -> Result<Option<ModpackUpdate>, IpcError> {
        let params = EntryModpackCheckParams {
            target: target.clone(),
            game_version: game_version.to_string(),
        };
        Ok(self
            .session
            .call_for::<ServerModpackCheckUpdate, InstanceModpackCheckUpdate>(target.kind, &params)
            .await?
            .update)
    }

    pub async fn remove(
        &self,
        target: &EntryTarget,
        keep_content: bool,
    ) -> Result<ModpackRemoveResult, IpcError> {
        let params = EntryModpackRemoveParams {
            target: target.clone(),
            keep_content,
        };
        self.session
            .call_for::<ServerModpackRemove, InstanceModpackRemove>(target.kind, &params)
            .await
    }
}
