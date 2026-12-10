use proto::content::{
    ContentDone, ContentListResult, ContentProjectGet, ContentSearch, ContentSources,
    ContentVersions, EntryContentAddParams, EntryContentCheckUpdatesParams,
    EntryContentEnableParams, EntryContentHoldParams, EntryContentListParams,
    EntryContentRemoveParams, EntryContentSetVersionParams, EntryContentUpdateParams,
    InstanceContentAdd, InstanceContentCheckUpdates, InstanceContentEnable, InstanceContentHold,
    InstanceContentList, InstanceContentRemove, InstanceContentSetVersion, InstanceContentUpdate,
    ProjectParams, ServerContentAdd, ServerContentCheckUpdates, ServerContentEnable,
    ServerContentHold, ServerContentList, ServerContentRemove, ServerContentSetVersion,
    ServerContentUpdate,
};
use proto::contract::Empty;
use proto::error::{EntryKind, EntryTarget};
use proto::modpack::{
    EntryModpackUpdateParams, InstanceModpackInstall, InstanceModpackInstallParams,
    InstanceModpackUpdate, ModpackDone, ModpackMove, ModpackRef, ModpackTarget,
    ServerModpackInstall, ServerModpackInstallParams, ServerModpackUpdate,
};
use wasmtime::component::{HasSelf, Linker};

use super::bindings::hestia::content::{content_install, content_read, types};
use crate::runtime::{GuestError, SandboxError, State};
use kernel::grant::tables::content::{INSTALL, READ};

fn target(entry: types::Entry) -> EntryTarget {
    EntryTarget::new(entry.kind.into(), entry.id)
}

macro_rules! by_side {
    ($link:expr, $params:expr, $server:ty, $instance:ty) => {
        match $params.target.kind {
            EntryKind::Server => $link.call::<$server>(&$params).await,
            EntryKind::Instance => $link.call::<$instance>(&$params).await,
        }
    };
}

macro_rules! job_by_side {
    ($link:expr, $params:expr, $server:ty, $instance:ty) => {
        match $params.target.kind {
            EntryKind::Server => $link.run_job::<$server>(&$params).await,
            EntryKind::Instance => $link.run_job::<$instance>(&$params).await,
        }
    };
}

impl types::Host for State {}

impl content_read::Host for State {
    async fn sources(&mut self) -> Result<Vec<types::SourceDecl>, GuestError> {
        let link = self.link(Some(READ), ("hestia:content/content-read", "sources"))?;
        let sources = link.call::<ContentSources>(&Empty {}).await?;
        Ok(sources.into_iter().map(Into::into).collect())
    }

    async fn search(
        &mut self,
        query: types::SearchQuery,
    ) -> Result<types::SearchResult, GuestError> {
        let link = self.link(Some(READ), ("hestia:content/content-read", "search"))?;
        Ok(link.call::<ContentSearch>(&query.into()).await?.into())
    }

    async fn project(
        &mut self,
        source: String,
        project: String,
        kind: Option<types::ContentKind>,
    ) -> Result<types::ContentProject, GuestError> {
        let link = self.link(Some(READ), ("hestia:content/content-read", "project"))?;
        let params = ProjectParams {
            source,
            project,
            kind: kind.map(Into::into),
        };
        Ok(link.call::<ContentProjectGet>(&params).await?.into())
    }

    async fn versions(
        &mut self,
        query: types::VersionQuery,
    ) -> Result<Vec<types::ContentVersion>, GuestError> {
        let link = self.link(Some(READ), ("hestia:content/content-read", "versions"))?;
        let versions = link.call::<ContentVersions>(&query.into()).await?;
        Ok(versions.into_iter().map(Into::into).collect())
    }

    async fn installed(
        &mut self,
        entry: types::Entry,
        kind: types::ContentKind,
    ) -> Result<Vec<types::InstalledContent>, GuestError> {
        let link = self.link(Some(READ), ("hestia:content/content-read", "installed"))?;
        let params = EntryContentListParams {
            target: target(entry),
            kind: kind.into(),
        };
        let listed: ContentListResult =
            by_side!(link, params, ServerContentList, InstanceContentList)?;
        Ok(listed.items.into_iter().map(Into::into).collect())
    }

    async fn check_updates(
        &mut self,
        entry: types::Entry,
        kind: types::ContentKind,
        refresh: bool,
    ) -> Result<Vec<types::ContentUpdate>, GuestError> {
        let link = self.link(Some(READ), ("hestia:content/content-read", "check-updates"))?;
        let params = EntryContentCheckUpdatesParams {
            target: target(entry),
            kind: kind.into(),
            refresh,
        };
        let updates = by_side!(
            link,
            params,
            ServerContentCheckUpdates,
            InstanceContentCheckUpdates
        )?;
        Ok(updates.into_iter().map(Into::into).collect())
    }
}

fn installed_pack(done: ModpackDone) -> content_install::PackInstalled {
    content_install::PackInstalled {
        entry: done.entry,
        entry_name: done.entry_name,
    }
}

impl content_install::Host for State {
    async fn add(
        &mut self,
        entry: types::Entry,
        kind: types::ContentKind,
        source: String,
        items: Vec<types::AddItem>,
    ) -> Result<types::Installed, GuestError> {
        let link = self.link_long(Some(INSTALL), ("hestia:content/content-install", "add"))?;
        let params = EntryContentAddParams {
            target: target(entry),
            spec: proto::content::ContentAddSpec {
                kind: kind.into(),
                source,
                items: items.into_iter().map(Into::into).collect(),
                ..Default::default()
            },
            id: String::new(),
        };
        let done: ContentDone = job_by_side!(link, params, ServerContentAdd, InstanceContentAdd)?;
        Ok(done.into())
    }

    async fn remove(
        &mut self,
        entry: types::Entry,
        kind: types::ContentKind,
        items: Vec<String>,
    ) -> Result<(), GuestError> {
        let link = self.link(Some(INSTALL), ("hestia:content/content-install", "remove"))?;
        let params = EntryContentRemoveParams {
            target: target(entry),
            kind: kind.into(),
            items,
            worlds: Vec::new(),
        };
        by_side!(link, params, ServerContentRemove, InstanceContentRemove)?;
        Ok(())
    }

    async fn enable(
        &mut self,
        entry: types::Entry,
        kind: types::ContentKind,
        item: String,
        enabled: bool,
    ) -> Result<(), GuestError> {
        let link = self.link(Some(INSTALL), ("hestia:content/content-install", "enable"))?;
        let params = EntryContentEnableParams {
            target: target(entry),
            kind: kind.into(),
            item,
            enabled,
            worlds: Vec::new(),
        };
        by_side!(link, params, ServerContentEnable, InstanceContentEnable)?;
        Ok(())
    }

    async fn hold(
        &mut self,
        entry: types::Entry,
        kind: types::ContentKind,
        item: String,
        held: bool,
    ) -> Result<(), GuestError> {
        let link = self.link(Some(INSTALL), ("hestia:content/content-install", "hold"))?;
        let params = EntryContentHoldParams {
            target: target(entry),
            kind: kind.into(),
            item,
            held,
        };
        by_side!(link, params, ServerContentHold, InstanceContentHold)?;
        Ok(())
    }

    async fn set_version(
        &mut self,
        entry: types::Entry,
        kind: types::ContentKind,
        item: String,
        version: String,
    ) -> Result<types::Installed, GuestError> {
        let link = self.link_long(
            Some(INSTALL),
            ("hestia:content/content-install", "set-version"),
        )?;
        let params = EntryContentSetVersionParams {
            target: target(entry),
            kind: kind.into(),
            item,
            version,
            ..Default::default()
        };
        let done: ContentDone = job_by_side!(
            link,
            params,
            ServerContentSetVersion,
            InstanceContentSetVersion
        )?;
        Ok(done.into())
    }

    async fn update(
        &mut self,
        entry: types::Entry,
        kind: types::ContentKind,
        items: Vec<String>,
    ) -> Result<types::Installed, GuestError> {
        let link = self.link_long(Some(INSTALL), ("hestia:content/content-install", "update"))?;
        let params = EntryContentUpdateParams {
            target: target(entry),
            kind: kind.into(),
            items,
            ..Default::default()
        };
        let done: ContentDone =
            job_by_side!(link, params, ServerContentUpdate, InstanceContentUpdate)?;
        Ok(done.into())
    }

    async fn install_pack(
        &mut self,
        side: types::EntryKind,
        pack: content_install::PackRef,
        target: content_install::PackTarget,
        eula: bool,
    ) -> Result<content_install::PackInstalled, GuestError> {
        let link = self.link_long(
            Some(INSTALL),
            ("hestia:content/content-install", "install-pack"),
        )?;
        let pack = ModpackRef {
            source: pack.source,
            project: pack.project,
            version: pack.version,
            url: pack.url,
            path: String::new(),
        };
        let target = match target {
            content_install::PackTarget::Create(name) => ModpackTarget::Create { name },
            content_install::PackTarget::Existing(entry) => ModpackTarget::Existing { entry },
        };
        let done: ModpackDone = match side.into() {
            EntryKind::Server => {
                link.run_job::<ServerModpackInstall>(&ServerModpackInstallParams {
                    pack,
                    target,
                    eula,
                    port: None,
                    id: String::new(),
                })
                .await?
            }
            EntryKind::Instance => {
                link.run_job::<InstanceModpackInstall>(&InstanceModpackInstallParams {
                    pack,
                    target,
                    id: String::new(),
                })
                .await?
            }
        };
        Ok(installed_pack(done))
    }

    async fn update_pack(
        &mut self,
        entry: types::Entry,
        version: String,
        allow_downgrade: bool,
    ) -> Result<content_install::PackInstalled, GuestError> {
        let link = self.link_long(
            Some(INSTALL),
            ("hestia:content/content-install", "update-pack"),
        )?;
        let params = EntryModpackUpdateParams {
            target: target(entry),
            to: ModpackMove {
                version,
                allow_downgrade,
                ..Default::default()
            },
            id: String::new(),
        };
        let done: ModpackDone =
            job_by_side!(link, params, ServerModpackUpdate, InstanceModpackUpdate)?;
        Ok(installed_pack(done))
    }
}

pub(crate) fn link(linker: &mut Linker<State>) -> Result<(), SandboxError> {
    types::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        .and_then(|()| content_read::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| {
            content_install::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        })
        .map_err(SandboxError::Engine)
}
