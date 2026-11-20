use proto::contract::Empty;
use proto::entry::{
    EntryConfigGetParams, EntryConfigSetParams, EntryRenameParams, EntryStopParams,
    InstanceConfigGet, InstanceConfigSet, InstanceRemove, InstanceRename, InstanceStop,
};
use proto::error::{EntryKind, EntryTarget};
use proto::instance::{
    InstanceCreate, InstanceCreateParams, InstanceInfoQuery, InstanceLaunch, InstanceLaunchParams,
    InstanceList, InstanceRef, InstanceServers, InstanceUpdate, InstanceUpdateParams,
    InstanceWorlds,
};
use proto::modpack::PackPolicy;
use proto::screenshot::{ScreenshotList, ScreenshotListParams};
use wasmtime::component::{HasSelf, Linker};

use super::bindings::hestia::instances::{instance_launch, instance_manage, instance_read, types};
use super::table::{LAUNCH, MANAGE, READ};
use crate::runtime::{GuestError, SandboxError, State};

fn named(instance: &str) -> Result<InstanceRef, GuestError> {
    match instance.trim() {
        "" => Err(GuestError::Invalid("an instance is required".into())),
        _ => Ok(InstanceRef {
            instance: instance.to_owned(),
        }),
    }
}

fn target(instance: &str) -> Result<EntryTarget, GuestError> {
    named(instance).map(|named| EntryTarget::new(EntryKind::Instance, named.instance))
}

impl types::Host for State {}

impl instance_read::Host for State {
    async fn list(&mut self) -> Result<Vec<types::Instance>, GuestError> {
        let link = self.link(Some(READ), ("hestia:instances/instance-read", "list"))?;
        let listed = link.call::<InstanceList>(&Empty {}).await?;
        Ok(listed
            .into_iter()
            .filter(|info| link.in_scope(&info.id))
            .map(Into::into)
            .collect())
    }

    async fn info(&mut self, instance: String) -> Result<types::Instance, GuestError> {
        let link = self.link(Some(READ), ("hestia:instances/instance-read", "info"))?;
        Ok(link
            .call::<InstanceInfoQuery>(&named(&instance)?)
            .await?
            .into())
    }

    async fn worlds(&mut self, instance: String) -> Result<Vec<types::WorldInfo>, GuestError> {
        let link = self.link(Some(READ), ("hestia:instances/instance-read", "worlds"))?;
        let worlds = link.call::<InstanceWorlds>(&named(&instance)?).await?;
        Ok(worlds.into_iter().map(Into::into).collect())
    }

    async fn servers(&mut self, instance: String) -> Result<Vec<types::ServerEntry>, GuestError> {
        let link = self.link(Some(READ), ("hestia:instances/instance-read", "servers"))?;
        let servers = link.call::<InstanceServers>(&named(&instance)?).await?;
        Ok(servers.into_iter().map(Into::into).collect())
    }

    async fn screenshots(
        &mut self,
        instance: String,
    ) -> Result<Vec<types::Screenshot>, GuestError> {
        let link = self.link(
            Some(READ),
            ("hestia:instances/instance-read", "screenshots"),
        )?;
        let listed = link
            .call::<ScreenshotList>(&ScreenshotListParams {
                instance: named(&instance)?.instance,
            })
            .await?;
        Ok(listed.screenshots.into_iter().map(Into::into).collect())
    }
}

impl instance_manage::Host for State {
    async fn create(
        &mut self,
        name: String,
        flavor: String,
        version: String,
        loader_version: Option<String>,
    ) -> Result<types::Instance, GuestError> {
        let link = self.link(Some(MANAGE), ("hestia:instances/instance-manage", "create"))?;
        let created = link
            .call::<InstanceCreate>(&InstanceCreateParams {
                name,
                flavor,
                version,
                loader_version,
                config: Vec::new(),
            })
            .await?;
        Ok(created.into())
    }

    async fn rename(&mut self, instance: String, name: String) -> Result<String, GuestError> {
        let link = self.link(Some(MANAGE), ("hestia:instances/instance-manage", "rename"))?;
        let renamed = link
            .call::<InstanceRename>(&EntryRenameParams {
                target: target(&instance)?,
                name,
            })
            .await?;
        Ok(renamed.id)
    }

    async fn remove(&mut self, instance: String) -> Result<(), GuestError> {
        let link = self.link(Some(MANAGE), ("hestia:instances/instance-manage", "remove"))?;
        link.call::<InstanceRemove>(&target(&instance)?).await?;
        Ok(())
    }

    async fn config_get(&mut self, instance: String, key: String) -> Result<String, GuestError> {
        let link = self.link(
            Some(MANAGE),
            ("hestia:instances/instance-manage", "config-get"),
        )?;
        let got = link
            .call::<InstanceConfigGet>(&EntryConfigGetParams {
                target: target(&instance)?,
                key,
            })
            .await?;
        Ok(got.value)
    }

    async fn config_set(
        &mut self,
        instance: String,
        key: String,
        value: String,
    ) -> Result<(), GuestError> {
        let link = self.link(
            Some(MANAGE),
            ("hestia:instances/instance-manage", "config-set"),
        )?;
        link.call::<InstanceConfigSet>(&EntryConfigSetParams {
            target: target(&instance)?,
            key,
            value,
        })
        .await?;
        Ok(())
    }

    async fn update(
        &mut self,
        instance: String,
        version: String,
        loader_version: Option<String>,
        allow_downgrade: bool,
    ) -> Result<types::Instance, GuestError> {
        let link = self.link(Some(MANAGE), ("hestia:instances/instance-manage", "update"))?;
        let done = link
            .run_job::<InstanceUpdate>(&InstanceUpdateParams {
                instance: named(&instance)?.instance,
                version,
                loader_version,
                allow_downgrade,
                pack: PackPolicy::default(),
                id: String::new(),
            })
            .await?;
        Ok(done.instance.into())
    }
}

impl instance_launch::Host for State {
    async fn launch(
        &mut self,
        instance: String,
        account: Option<String>,
        new_session: bool,
    ) -> Result<types::Session, GuestError> {
        let link = self.link(Some(LAUNCH), ("hestia:instances/instance-launch", "launch"))?;
        let done = link
            .run_job::<InstanceLaunch>(&InstanceLaunchParams {
                instance: named(&instance)?.instance,
                account: account.unwrap_or_default(),
                new_session,
                ..InstanceLaunchParams::default()
            })
            .await?;
        Ok(types::Session {
            process_id: done.process_id,
            pid: done.pid,
        })
    }

    async fn stop(&mut self, instance: String, session: Option<String>) -> Result<(), GuestError> {
        let link = self.link(Some(LAUNCH), ("hestia:instances/instance-launch", "stop"))?;
        link.call::<InstanceStop>(&EntryStopParams {
            target: target(&instance)?,
            session,
        })
        .await?;
        Ok(())
    }
}

/// Only the package's own interfaces: the kernel's `types` is already linked.
pub(crate) fn link(linker: &mut Linker<State>) -> Result<(), SandboxError> {
    types::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        .and_then(|()| instance_read::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| {
            instance_manage::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        })
        .and_then(|()| {
            instance_launch::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        })
        .map_err(SandboxError::Engine)
}
