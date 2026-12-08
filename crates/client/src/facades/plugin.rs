use ipc::errors::IpcError;

use crate::session::Session;

pub struct Plugin<'a> {
    pub(crate) session: &'a Session,
}

impl Plugin<'_> {
    pub async fn list(&self) -> Result<Vec<proto::plugin::PluginInfo>, IpcError> {
        self.session
            .call::<proto::plugin::PluginList>(&proto::Empty {})
            .await
    }

    pub async fn grant(&self, id: &str) -> Result<proto::plugin::InstalledGrant, IpcError> {
        self.session
            .call::<proto::plugin::PluginGrant>(&proto::plugin::PluginTarget { id: id.into() })
            .await
    }

    pub async fn icon(&self, id: &str) -> Result<proto::plugin::PluginIcon, IpcError> {
        self.session
            .call::<proto::plugin::PluginIconRead>(&proto::plugin::PluginTarget { id: id.into() })
            .await
    }

    pub async fn readme(&self, id: &str) -> Result<proto::plugin::PluginReadme, IpcError> {
        self.session
            .call::<proto::plugin::PluginReadmeRead>(&proto::plugin::PluginTarget { id: id.into() })
            .await
    }

    pub async fn badges(&self) -> Result<Vec<proto::plugin::PluginBadge>, IpcError> {
        self.session
            .call::<proto::plugin::PluginBadges>(&proto::Empty {})
            .await
    }

    pub async fn ui_state(&self, id: &str) -> Result<proto::plugin::PluginUiState, IpcError> {
        self.session
            .call::<proto::plugin::PluginUiStateRead>(&proto::plugin::PluginTarget {
                id: id.into(),
            })
            .await
    }

    pub async fn set_ui_state(
        &self,
        params: &proto::plugin::PluginUiStateParams,
    ) -> Result<proto::plugin::PluginUiState, IpcError> {
        self.session
            .call::<proto::plugin::PluginUiStateWrite>(params)
            .await
    }

    pub async fn enable(&self, id: &str) -> Result<proto::plugin::PluginInfo, IpcError> {
        self.session
            .call::<proto::plugin::PluginEnable>(&proto::plugin::PluginTarget { id: id.into() })
            .await
    }

    pub async fn disable(
        &self,
        id: &str,
        cascade: bool,
    ) -> Result<proto::plugin::PluginInfo, IpcError> {
        self.session
            .call::<proto::plugin::PluginDisable>(&proto::plugin::PluginDisableParams {
                id: id.into(),
                cascade,
            })
            .await
    }

    pub async fn inspect(&self, path: &str) -> Result<proto::plugin::Inspection, IpcError> {
        self.session
            .call::<proto::plugin::PluginInspect>(&proto::plugin::PluginPackage {
                path: path.into(),
            })
            .await
    }

    pub async fn install(
        &self,
        path: &str,
        approval_digest: &str,
        choice: proto::plugin::Choice,
    ) -> Result<proto::plugin::PluginInfo, IpcError> {
        self.session
            .call::<proto::plugin::PluginInstall>(&proto::plugin::PluginInstallParams {
                path: path.into(),
                approval_digest: approval_digest.into(),
                choice,
            })
            .await
    }

    pub async fn set_permission(
        &self,
        id: &str,
        permission: &str,
        granted: bool,
    ) -> Result<proto::plugin::PluginInfo, IpcError> {
        self.session
            .call::<proto::plugin::PluginPermission>(&proto::plugin::PluginPermissionParams {
                id: id.into(),
                permission: permission.into(),
                granted,
            })
            .await
    }

    pub async fn remove(&self, id: &str) -> Result<(), IpcError> {
        self.session
            .call::<proto::plugin::PluginRemove>(&proto::plugin::PluginTarget { id: id.into() })
            .await
            .map(|_| ())
    }

    pub async fn set_secret(&self, id: &str, key: &str, value: &str) -> Result<(), IpcError> {
        self.session
            .call::<proto::plugin::PluginSecretSet>(&proto::plugin::PluginSecretParams {
                id: id.into(),
                key: key.into(),
                value: value.into(),
            })
            .await
            .map(|_| ())
    }

    pub async fn repositories(&self) -> Result<Vec<proto::plugin::RepositoryInfo>, IpcError> {
        self.session
            .call::<proto::plugin::PluginRepoList>(&proto::Empty {})
            .await
    }

    pub async fn inspect_repository(
        &self,
        link: &str,
    ) -> Result<proto::plugin::RepositoryPreview, IpcError> {
        self.session
            .call::<proto::plugin::PluginRepoInspect>(&proto::plugin::PluginRepoLink {
                link: link.into(),
            })
            .await
    }

    pub async fn add_repository(
        &self,
        link: &str,
        signer: &str,
    ) -> Result<proto::plugin::RepositoryInfo, IpcError> {
        self.session
            .call::<proto::plugin::PluginRepoAdd>(&proto::plugin::PluginRepoAddParams {
                link: link.into(),
                signer: signer.into(),
            })
            .await
    }

    pub async fn listing_readme(
        &self,
        repository: &str,
        id: &str,
    ) -> Result<proto::plugin::PluginReadme, IpcError> {
        self.session
            .call::<proto::plugin::PluginListingReadme>(&proto::plugin::PluginListingTarget {
                repository: repository.into(),
                id: id.into(),
            })
            .await
    }

    pub async fn browse(&self) -> Result<proto::plugin::Catalogue, IpcError> {
        self.session
            .call::<proto::plugin::PluginRepoBrowse>(&proto::Empty {})
            .await
    }

    pub async fn remove_repository(&self, id: &str) -> Result<(), IpcError> {
        self.session
            .call::<proto::plugin::PluginRepoRemove>(&proto::plugin::PluginTarget { id: id.into() })
            .await
            .map(|_| ())
    }

    /// Blocks until the job settles.
    pub async fn run(
        &self,
        params: &proto::plugin::PluginRunParams,
        on_progress: impl Fn(&proto::plugin::PluginRunProgress) + Send + Sync + 'static,
        on_plugin: impl Fn(&ipc::protocol::Event) + Send + Sync + 'static,
    ) -> Result<(), IpcError> {
        self.session
            .run_job_drawing::<proto::plugin::PluginRun>(&params.id, params, on_progress, on_plugin)
            .await
            .map(|_| ())
    }

    pub async fn inspect_release(
        &self,
        release: &proto::plugin::PluginReleaseParams,
    ) -> Result<proto::plugin::Inspection, IpcError> {
        self.session
            .call::<proto::plugin::PluginInspectRelease>(release)
            .await
    }

    pub async fn install_release(
        &self,
        release: proto::plugin::PluginReleaseParams,
        approval_digest: &str,
        choice: proto::plugin::Choice,
    ) -> Result<proto::plugin::PluginInfo, IpcError> {
        self.session
            .call::<proto::plugin::PluginInstallRelease>(
                &proto::plugin::PluginInstallReleaseParams {
                    release,
                    approval_digest: approval_digest.into(),
                    choice,
                },
            )
            .await
    }

    pub async fn updates(&self) -> Result<proto::plugin::PluginUpdatesResult, IpcError> {
        self.session
            .call::<proto::plugin::PluginUpdates>(&proto::Empty {})
            .await
    }

    pub async fn inspect_update(
        &self,
        id: &str,
    ) -> Result<proto::plugin::UpdateInspection, IpcError> {
        self.session
            .call::<proto::plugin::PluginUpdateInspect>(&proto::plugin::PluginTarget {
                id: id.into(),
            })
            .await
    }

    pub async fn update(
        &self,
        id: &str,
        approval_digest: &str,
        entries: Option<proto::plugin::EntryScope>,
    ) -> Result<proto::plugin::PluginInfo, IpcError> {
        self.session
            .call::<proto::plugin::PluginUpdateApply>(&proto::plugin::PluginUpdateApplyParams {
                id: id.into(),
                approval_digest: approval_digest.into(),
                entries,
            })
            .await
    }

    pub async fn set_entries(
        &self,
        id: &str,
        entries: proto::plugin::EntryScope,
    ) -> Result<proto::plugin::PluginInfo, IpcError> {
        self.session
            .call::<proto::plugin::PluginEntries>(&proto::plugin::PluginEntriesParams {
                id: id.into(),
                entries,
            })
            .await
    }

    pub async fn answer(
        &self,
        request: &str,
        plugin: &str,
        accepted: bool,
    ) -> Result<(), IpcError> {
        self.session
            .call::<proto::plugin::PluginAnswer>(&proto::plugin::PluginAnswerParams {
                request: request.into(),
                plugin: plugin.into(),
                accepted,
            })
            .await
            .map(|_| ())
    }
}
