use ipc::errors::IpcError;
use proto::entry::{
    EntryConfigGetParams, EntryConfigSetParams, EntryFlavors, EntryFlavorsParams, EntryLoaders,
    EntryLoadersParams, EntryLogsParams, EntryRenameParams, EntryRenamed, EntryStopParams,
    EntryVersions, EntryVersionsParams, InstanceConfigGet, InstanceConfigList, InstanceConfigSet,
    InstanceLogs, InstanceRemove, InstanceRename, InstanceStop, ServerConfigGet, ServerConfigList,
    ServerConfigSet, ServerLogs, ServerRemove, ServerRename, ServerStop,
};
use proto::error::{EntryKind, EntryTarget};
use proto::minecraft::{ConfigEntry, Edition, EditionCatalogue, GameVersion};
use proto::process::ProcessLogLine;

use crate::session::Session;

pub struct Entry<'a> {
    pub(crate) session: &'a Session,
}

impl Entry<'_> {
    pub async fn flavors(&self, kind: EntryKind) -> Result<Vec<EditionCatalogue>, IpcError> {
        let params = EntryFlavorsParams { kind };
        Ok(self.session.call::<EntryFlavors>(&params).await?.editions)
    }

    pub async fn versions(
        &self,
        kind: EntryKind,
        edition: Edition,
        flavor: &str,
    ) -> Result<Vec<GameVersion>, IpcError> {
        let params = EntryVersionsParams {
            kind,
            edition,
            flavor: flavor.to_string(),
        };
        self.session.call::<EntryVersions>(&params).await
    }

    pub async fn loaders(
        &self,
        kind: EntryKind,
        edition: Edition,
        flavor: &str,
        version: &str,
    ) -> Result<Vec<String>, IpcError> {
        let params = EntryLoadersParams {
            kind,
            edition,
            flavor: flavor.to_string(),
            version: version.to_string(),
        };
        self.session.call::<EntryLoaders>(&params).await
    }

    pub async fn remove(&self, target: &EntryTarget) -> Result<(), IpcError> {
        self.session
            .call_for::<ServerRemove, InstanceRemove>(target.kind, target)
            .await?;
        Ok(())
    }

    /// Rename a stopped entry; the id (directory slug) is re-derived from the
    /// new name.
    pub async fn rename(&self, target: &EntryTarget, name: &str) -> Result<EntryRenamed, IpcError> {
        let params = EntryRenameParams {
            target: target.clone(),
            name: name.to_string(),
        };
        self.session
            .call_for::<ServerRename, InstanceRename>(target.kind, &params)
            .await
    }

    pub async fn stop(
        &self,
        target: &EntryTarget,
        session: Option<String>,
    ) -> Result<(), IpcError> {
        let params = EntryStopParams {
            target: target.clone(),
            session,
        };
        self.session
            .call_for::<ServerStop, InstanceStop>(target.kind, &params)
            .await?;
        Ok(())
    }

    pub async fn logs(
        &self,
        target: &EntryTarget,
        session: Option<String>,
        tail: Option<usize>,
    ) -> Result<Vec<ProcessLogLine>, IpcError> {
        let params = EntryLogsParams {
            target: target.clone(),
            session,
            tail,
        };
        self.session
            .call_for::<ServerLogs, InstanceLogs>(target.kind, &params)
            .await
    }

    /// Read one setting; `None` when it is not set (a `not_found` from the
    /// daemon).
    pub async fn config_get(
        &self,
        target: &EntryTarget,
        key: &str,
    ) -> Result<Option<String>, IpcError> {
        let params = EntryConfigGetParams {
            target: target.clone(),
            key: key.to_string(),
        };
        Ok(self
            .session
            .try_call_for::<ServerConfigGet, InstanceConfigGet>(target.kind, &params)
            .await?
            .map(|r| r.value))
    }

    pub async fn config_set(
        &self,
        target: &EntryTarget,
        key: &str,
        value: &str,
    ) -> Result<(), IpcError> {
        let params = EntryConfigSetParams {
            target: target.clone(),
            key: key.to_string(),
            value: value.to_string(),
        };
        self.session
            .call_for::<ServerConfigSet, InstanceConfigSet>(target.kind, &params)
            .await?;
        Ok(())
    }

    pub async fn config_list(&self, target: &EntryTarget) -> Result<Vec<ConfigEntry>, IpcError> {
        Ok(self
            .session
            .call_for::<ServerConfigList, InstanceConfigList>(target.kind, target)
            .await?
            .entries)
    }
}
