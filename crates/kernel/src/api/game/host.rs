use proto::accounts::AccountList;
use proto::contract::Empty;
use proto::entry::{
    EntryFlavors, EntryFlavorsParams, EntryLoaders, EntryLoadersParams, EntryVersions,
    EntryVersionsParams,
};
use proto::java::{
    JavaInstall, JavaInstallParams, JavaList, JavaReleases, JavaUninstall, JavaUninstallParams,
};
use proto::minecraft::Edition;
use proto::process::ProcessList;
use wasmtime::component::{HasSelf, Linker};

use super::bindings::hestia::game::{
    accounts, flavors, java_install, java_read, java_uninstall, processes, types,
};
use super::convert;
use crate::grant::game::{
    ACCOUNT_READ, GAME_READ, JAVA_INSTALL, JAVA_READ, JAVA_UNINSTALL, PROCESS_READ,
};
use crate::runtime::{GuestError, SandboxError, State};

impl types::Host for State {}

impl flavors::Host for State {
    async fn offered(
        &mut self,
        side: types::Side,
        edition: types::Edition,
    ) -> Result<Vec<types::Flavor>, GuestError> {
        let link = self.link(Some(GAME_READ), ("hestia:game/flavors", "offered"))?;
        let edition = Edition::from(edition);
        let catalogue = link
            .call::<EntryFlavors>(&EntryFlavorsParams { kind: side.into() })
            .await?;
        Ok(catalogue
            .editions
            .into_iter()
            .filter(|offered| offered.edition == edition)
            .flat_map(|offered| offered.flavors)
            .map(Into::into)
            .collect())
    }

    async fn versions(
        &mut self,
        side: types::Side,
        edition: types::Edition,
        flavor: String,
    ) -> Result<Vec<types::GameVersion>, GuestError> {
        let link = self.link(Some(GAME_READ), ("hestia:game/flavors", "versions"))?;
        let versions = link
            .call::<EntryVersions>(&EntryVersionsParams {
                kind: side.into(),
                edition: edition.into(),
                flavor,
            })
            .await?;
        Ok(versions.into_iter().map(Into::into).collect())
    }

    async fn loaders(
        &mut self,
        side: types::Side,
        edition: types::Edition,
        flavor: String,
        version: String,
    ) -> Result<Vec<String>, GuestError> {
        let link = self.link(Some(GAME_READ), ("hestia:game/flavors", "loaders"))?;
        link.call::<EntryLoaders>(&EntryLoadersParams {
            kind: side.into(),
            edition: edition.into(),
            flavor,
            version,
        })
        .await
    }
}

impl java_read::Host for State {
    async fn installed(&mut self) -> Result<Vec<types::JavaRuntime>, GuestError> {
        let link = self.link(Some(JAVA_READ), ("hestia:game/java-read", "installed"))?;
        let runtimes = link.call::<JavaList>(&Empty {}).await?;
        Ok(runtimes.into_iter().map(Into::into).collect())
    }

    async fn releases(&mut self) -> Result<Vec<types::JavaRelease>, GuestError> {
        let link = self.link(Some(JAVA_READ), ("hestia:game/java-read", "releases"))?;
        let releases = link.call::<JavaReleases>(&Empty {}).await?;
        Ok(releases.into_iter().map(Into::into).collect())
    }
}

impl java_install::Host for State {
    async fn install(
        &mut self,
        major: i32,
        force: bool,
        provider: Option<String>,
    ) -> Result<types::JavaRuntime, GuestError> {
        let link = self.link(Some(JAVA_INSTALL), ("hestia:game/java-install", "install"))?;
        let done = link
            .run_job::<JavaInstall>(&JavaInstallParams {
                major,
                id: String::new(),
                force,
                provider,
            })
            .await?;
        Ok(done.runtime.into())
    }
}

impl java_uninstall::Host for State {
    async fn uninstall(&mut self, major: i32) -> Result<(), GuestError> {
        let link = self.link(
            Some(JAVA_UNINSTALL),
            ("hestia:game/java-uninstall", "uninstall"),
        )?;
        link.call::<JavaUninstall>(&JavaUninstallParams { major })
            .await?;
        Ok(())
    }
}

impl accounts::Host for State {
    async fn signed_in(&mut self) -> Result<Vec<types::Account>, GuestError> {
        let link = self.link(Some(ACCOUNT_READ), ("hestia:game/accounts", "signed-in"))?;
        let listed = link.call::<AccountList>(&Empty {}).await?;
        Ok(listed.accounts.into_iter().map(Into::into).collect())
    }
}

impl processes::Host for State {
    async fn tracked(&mut self) -> Result<Vec<types::Process>, GuestError> {
        let link = self.link(Some(PROCESS_READ), ("hestia:game/processes", "tracked"))?;
        let listed = link.call::<ProcessList>(&Empty {}).await?;
        Ok(listed
            .into_iter()
            .filter_map(convert::process)
            .filter(|process| link.in_scope(&process.entry))
            .collect())
    }
}

/// Only the package's own interfaces: the kernel's `types` is already linked.
pub(crate) fn link(linker: &mut Linker<State>) -> Result<(), SandboxError> {
    types::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        .and_then(|()| flavors::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| java_read::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| java_install::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| {
            java_uninstall::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        })
        .and_then(|()| accounts::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| processes::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .map_err(SandboxError::Engine)
}
