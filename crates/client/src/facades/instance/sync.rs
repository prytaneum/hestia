use std::collections::BTreeSet;

use crate::{IpcError, Session};

pub struct Sync<'a> {
    pub(crate) session: &'a Session,
}

impl Sync<'_> {
    pub async fn get(&self) -> Result<proto::instance::SyncConfig, IpcError> {
        self.session
            .call::<proto::instance::SyncGet>(&proto::Empty {})
            .await
    }

    pub async fn sources(
        &self,
        unit: proto::instance::SyncUnit,
    ) -> Result<Vec<proto::instance::SyncSource>, IpcError> {
        let params = proto::instance::SyncSourcesParams { unit };
        self.session
            .call::<proto::instance::SyncSources>(&params)
            .await
    }

    /// `source` may be empty only when at most one instance holds the file.
    pub async fn enable(
        &self,
        unit: proto::instance::SyncUnit,
        source: &str,
    ) -> Result<proto::instance::SyncConfig, IpcError> {
        let params = proto::instance::SyncEnableParams {
            unit,
            source: source.to_string(),
        };
        self.session
            .call::<proto::instance::SyncEnable>(&params)
            .await
    }

    pub async fn disable(
        &self,
        unit: proto::instance::SyncUnit,
    ) -> Result<proto::instance::SyncConfig, IpcError> {
        let params = proto::instance::SyncDisableParams { unit };
        self.session
            .call::<proto::instance::SyncDisable>(&params)
            .await
    }

    pub async fn set_unsynced(
        &self,
        unsynced: BTreeSet<String>,
    ) -> Result<proto::instance::SyncConfig, IpcError> {
        let params = proto::instance::SyncKeysParams { unsynced };
        self.session
            .call::<proto::instance::SyncKeys>(&params)
            .await
    }

    pub async fn options(&self) -> Result<Vec<proto::instance::SyncOption>, IpcError> {
        Ok(self
            .session
            .call::<proto::instance::SyncOptionsGet>(&proto::Empty {})
            .await?
            .options)
    }

    pub async fn set_option(
        &self,
        key: &str,
        value: &str,
    ) -> Result<Vec<proto::instance::SyncOption>, IpcError> {
        let params = proto::instance::SyncOptionSetParams {
            key: key.to_string(),
            value: value.to_string(),
        };
        Ok(self
            .session
            .call::<proto::instance::SyncOptionSet>(&params)
            .await?
            .options)
    }

    pub async fn packs(&self) -> Result<Vec<proto::instance::SharedPack>, IpcError> {
        Ok(self
            .session
            .call::<proto::instance::SyncPacks>(&proto::Empty {})
            .await?
            .packs)
    }

    pub async fn set_pack(
        &self,
        pack: &str,
        enabled: bool,
    ) -> Result<Vec<proto::instance::SharedPack>, IpcError> {
        Ok(self
            .session
            .call::<proto::instance::SyncPackSet>(&proto::instance::SyncPackSetParams {
                pack: pack.to_string(),
                enabled,
            })
            .await?
            .packs)
    }

    pub async fn remove_pack(
        &self,
        pack: &str,
    ) -> Result<Vec<proto::instance::SharedPack>, IpcError> {
        Ok(self
            .session
            .call::<proto::instance::SyncPackRemove>(&proto::instance::SyncPackRemoveParams {
                pack: pack.to_string(),
            })
            .await?
            .packs)
    }

    pub async fn status(&self) -> Result<Vec<proto::instance::InstanceSyncStatus>, IpcError> {
        self.session
            .call::<proto::instance::SyncStatus>(&proto::Empty {})
            .await
    }

    /// `shared` unset returns the instance to following the catalogue.
    pub async fn set_instance_unit(
        &self,
        instance: &str,
        unit: proto::instance::SyncUnit,
        shared: Option<bool>,
    ) -> Result<proto::instance::InstanceSyncStatus, IpcError> {
        let params = proto::instance::InstanceSyncUnitParams {
            instance: instance.to_string(),
            unit,
            shared,
        };
        self.session
            .call::<proto::instance::InstanceSyncUnit>(&params)
            .await
    }

    pub async fn set_instance_unsynced(
        &self,
        instance: &str,
        unsynced: BTreeSet<String>,
    ) -> Result<proto::instance::InstanceSyncStatus, IpcError> {
        let params = proto::instance::InstanceSyncKeysParams {
            instance: instance.to_string(),
            unsynced,
        };
        self.session
            .call::<proto::instance::InstanceSyncKeys>(&params)
            .await
    }
}
