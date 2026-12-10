use proto::plugin::{
    Catalogue, Choice, EntryScope, Inspection, InstalledGrant, PluginAnswer, PluginAnswerParams,
    PluginBadge, PluginBadges, PluginDisable, PluginDisableParams, PluginEnable, PluginEntries,
    PluginEntriesParams, PluginGrant, PluginIcon, PluginIconRead, PluginInfo, PluginInspect,
    PluginInspectRelease, PluginInstall, PluginInstallParams, PluginInstallRelease,
    PluginInstallReleaseParams, PluginList, PluginListingReadme, PluginListingTarget,
    PluginPackage, PluginPermission, PluginPermissionParams, PluginReadme, PluginReadmeRead,
    PluginReleaseParams, PluginRemove, PluginRepoAdd, PluginRepoAddParams, PluginRepoBrowse,
    PluginRepoInspect, PluginRepoLink, PluginRepoList, PluginRepoRemove, PluginRun,
    PluginRunParams, PluginRunProgress, PluginSecretParams, PluginSecretSet, PluginTarget,
    PluginUiState, PluginUiStateParams, PluginUiStateRead, PluginUiStateWrite, PluginUpdateApply,
    PluginUpdateApplyParams, PluginUpdateInspect, PluginUpdates, PluginUpdatesResult,
    RepositoryInfo, RepositoryPreview, UpdateInspection,
};

use crate::{Event, IpcError, Session};

pub struct Plugin<'a> {
    pub(crate) session: &'a Session,
}

impl Plugin<'_> {
    pub async fn list(&self) -> Result<Vec<PluginInfo>, IpcError> {
        self.session.call::<PluginList>(&proto::Empty {}).await
    }

    pub async fn grant(&self, id: &str) -> Result<InstalledGrant, IpcError> {
        self.session.call::<PluginGrant>(&target(id)).await
    }

    pub async fn icon(&self, id: &str) -> Result<PluginIcon, IpcError> {
        self.session.call::<PluginIconRead>(&target(id)).await
    }

    pub async fn readme(&self, id: &str) -> Result<PluginReadme, IpcError> {
        self.session.call::<PluginReadmeRead>(&target(id)).await
    }

    pub async fn badges(&self) -> Result<Vec<PluginBadge>, IpcError> {
        self.session.call::<PluginBadges>(&proto::Empty {}).await
    }

    pub async fn ui_state(&self, id: &str) -> Result<PluginUiState, IpcError> {
        self.session.call::<PluginUiStateRead>(&target(id)).await
    }

    pub async fn set_ui_state(
        &self,
        params: &PluginUiStateParams,
    ) -> Result<PluginUiState, IpcError> {
        self.session.call::<PluginUiStateWrite>(params).await
    }

    pub async fn enable(&self, id: &str) -> Result<PluginInfo, IpcError> {
        self.session.call::<PluginEnable>(&target(id)).await
    }

    pub async fn disable(&self, id: &str, cascade: bool) -> Result<PluginInfo, IpcError> {
        let params = PluginDisableParams {
            id: id.into(),
            cascade,
        };
        self.session.call::<PluginDisable>(&params).await
    }

    pub async fn inspect(&self, path: &str) -> Result<Inspection, IpcError> {
        let params = PluginPackage { path: path.into() };
        self.session.call::<PluginInspect>(&params).await
    }

    pub async fn install(
        &self,
        path: &str,
        approval_digest: &str,
        choice: Choice,
    ) -> Result<PluginInfo, IpcError> {
        let params = PluginInstallParams {
            path: path.into(),
            approval_digest: approval_digest.into(),
            choice,
        };
        self.session.call::<PluginInstall>(&params).await
    }

    pub async fn set_permission(
        &self,
        id: &str,
        permission: &str,
        granted: bool,
    ) -> Result<PluginInfo, IpcError> {
        let params = PluginPermissionParams {
            id: id.into(),
            permission: permission.into(),
            granted,
        };
        self.session.call::<PluginPermission>(&params).await
    }

    pub async fn remove(&self, id: &str) -> Result<(), IpcError> {
        self.session.call::<PluginRemove>(&target(id)).await?;
        Ok(())
    }

    pub async fn set_secret(&self, id: &str, key: &str, value: &str) -> Result<(), IpcError> {
        let params = PluginSecretParams {
            id: id.into(),
            key: key.into(),
            value: value.into(),
        };
        self.session.call::<PluginSecretSet>(&params).await?;
        Ok(())
    }

    pub async fn repositories(&self) -> Result<Vec<RepositoryInfo>, IpcError> {
        self.session.call::<PluginRepoList>(&proto::Empty {}).await
    }

    pub async fn inspect_repository(&self, link: &str) -> Result<RepositoryPreview, IpcError> {
        let params = PluginRepoLink { link: link.into() };
        self.session.call::<PluginRepoInspect>(&params).await
    }

    pub async fn add_repository(
        &self,
        link: &str,
        signer: &str,
    ) -> Result<RepositoryInfo, IpcError> {
        let params = PluginRepoAddParams {
            link: link.into(),
            signer: signer.into(),
        };
        self.session.call::<PluginRepoAdd>(&params).await
    }

    pub async fn listing_readme(
        &self,
        repository: &str,
        id: &str,
    ) -> Result<PluginReadme, IpcError> {
        let params = PluginListingTarget {
            repository: repository.into(),
            id: id.into(),
        };
        self.session.call::<PluginListingReadme>(&params).await
    }

    pub async fn browse(&self) -> Result<Catalogue, IpcError> {
        self.session
            .call::<PluginRepoBrowse>(&proto::Empty {})
            .await
    }

    pub async fn remove_repository(&self, id: &str) -> Result<(), IpcError> {
        self.session.call::<PluginRepoRemove>(&target(id)).await?;
        Ok(())
    }

    /// Blocks until the job settles.
    pub async fn run(
        &self,
        params: &PluginRunParams,
        on_progress: impl Fn(&PluginRunProgress) + Send + Sync + 'static,
        on_plugin: impl Fn(&Event) + Send + Sync + 'static,
    ) -> Result<(), IpcError> {
        self.session
            .run_job_drawing::<PluginRun>(&params.id, params, on_progress, on_plugin)
            .await?;
        Ok(())
    }

    pub async fn inspect_release(
        &self,
        release: &PluginReleaseParams,
    ) -> Result<Inspection, IpcError> {
        self.session.call::<PluginInspectRelease>(release).await
    }

    pub async fn install_release(
        &self,
        release: PluginReleaseParams,
        approval_digest: &str,
        choice: Choice,
    ) -> Result<PluginInfo, IpcError> {
        let params = PluginInstallReleaseParams {
            release,
            approval_digest: approval_digest.into(),
            choice,
        };
        self.session.call::<PluginInstallRelease>(&params).await
    }

    pub async fn updates(&self) -> Result<PluginUpdatesResult, IpcError> {
        self.session.call::<PluginUpdates>(&proto::Empty {}).await
    }

    pub async fn inspect_update(&self, id: &str) -> Result<UpdateInspection, IpcError> {
        self.session.call::<PluginUpdateInspect>(&target(id)).await
    }

    pub async fn update(
        &self,
        id: &str,
        approval_digest: &str,
        entries: Option<EntryScope>,
    ) -> Result<PluginInfo, IpcError> {
        let params = PluginUpdateApplyParams {
            id: id.into(),
            approval_digest: approval_digest.into(),
            entries,
        };
        self.session.call::<PluginUpdateApply>(&params).await
    }

    pub async fn set_entries(&self, id: &str, entries: EntryScope) -> Result<PluginInfo, IpcError> {
        let params = PluginEntriesParams {
            id: id.into(),
            entries,
        };
        self.session.call::<PluginEntries>(&params).await
    }

    pub async fn answer(
        &self,
        request: &str,
        plugin: &str,
        accepted: bool,
    ) -> Result<(), IpcError> {
        let params = PluginAnswerParams {
            request: request.into(),
            plugin: plugin.into(),
            accepted,
        };
        self.session.call::<PluginAnswer>(&params).await?;
        Ok(())
    }
}

fn target(id: &str) -> PluginTarget {
    PluginTarget { id: id.into() }
}
