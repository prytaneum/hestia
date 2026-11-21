use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use proto::content::{
    ContentKind, ContentProject, ContentVersion, SearchQuery, SearchResult, VersionQuery,
};
use proto::java::JavaRelease;
use proto::minecraft::GameVersion;
use proto::plugin::PluginState;
use proto::profile::{InstanceProfile, ServerProfile};
use proto::provider::pack::{PackMember, PackRead, PackWritten, WriteQuery};

use super::guests::Guest;
use super::running::Entry;
use super::{Kind, Plugins};
use crate::api::content::{
    ContentOp, Contented, PackDecl, PackOp, Packed, SourceDecl, UrlRef, CONTENT_PROVIDE,
    CONTENT_PROVIDER, PACK_PROVIDE, PACK_PROVIDER,
};
use crate::api::game::{
    Arch, FlavorDecl, FlavorOp, Flavored, JavaOp, JavaPackage, Javaed, Os, PlannedFile, Side,
    FLAVOR_PROVIDE, JAVA_PROVIDE,
};
use crate::api::Chain;
use crate::error::PluginError;
use crate::runtime::{Loaded, Sandbox, SandboxError};
use crate::vetting::Policy;

#[derive(Default, Clone)]
pub(crate) struct Offers {
    flavors: Vec<FlavorDecl>,
    java: Option<String>,
    source: Option<SourceDecl>,
    pack: Option<PackDecl>,
}

impl Offers {
    fn none(&self) -> bool {
        self.flavors.is_empty()
            && self.java.is_none()
            && self.source.is_none()
            && self.pack.is_none()
    }
}

/// Called with the registry's plugin list unlocked, so an implementation may call back into
/// the registry only through a [`Provider`].
pub trait Providers: Send + Sync {
    /// Replaces any flavors the plugin offered before.
    fn flavors(&self, provider: Provider, flavors: Vec<FlavorDecl>);

    fn java(&self, provider: Provider, id: String);

    fn source(&self, provider: Provider, source: SourceDecl);

    fn pack(&self, provider: Provider, pack: PackDecl);

    /// The plugin was disabled, replaced or removed.
    fn withdrawn(&self, plugin: &str);
}

/// Every download the plugin names is the host's to make, under [`Provider::policy`].
#[derive(Clone)]
pub struct Provider {
    plugins: Weak<Plugins>,
    plugin: String,
    policy: Arc<Policy>,
}

impl Provider {
    pub fn plugin(&self) -> &str {
        &self.plugin
    }

    /// The hosts the user granted; any file the plugin names must come from them.
    pub fn policy(&self) -> Arc<Policy> {
        self.policy.clone()
    }

    async fn flavored(&self, op: FlavorOp<'_>) -> Result<Flavored, PluginError> {
        self.plugins()?.flavored(&self.plugin, op).await
    }

    async fn javaed(&self, op: JavaOp) -> Result<Javaed, PluginError> {
        self.plugins()?.javaed(&self.plugin, op).await
    }

    async fn contented(&self, op: ContentOp<'_>) -> Result<Contented, PluginError> {
        self.plugins()?.contented(&self.plugin, op).await
    }

    async fn packed(&self, op: PackOp<'_>) -> Result<Packed, PluginError> {
        self.plugins()?.packed(&self.plugin, op).await
    }

    fn plugins(&self) -> Result<Arc<Plugins>, PluginError> {
        self.plugins
            .upgrade()
            .ok_or_else(|| PluginError::NotEnabled(self.plugin.clone()))
    }

    pub async fn versions(&self, flavor: &str) -> Result<Vec<GameVersion>, PluginError> {
        match self.flavored(FlavorOp::Versions(flavor)).await? {
            Flavored::Versions(versions) => Ok(versions),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn loader_versions(
        &self,
        flavor: &str,
        game: &str,
    ) -> Result<Vec<String>, PluginError> {
        match self
            .flavored(FlavorOp::LoaderVersions(flavor, game))
            .await?
        {
            Flavored::Loaders(loaders) => Ok(loaders),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn resolve_server(
        &self,
        flavor: &str,
        version: &str,
        loader_version: Option<&str>,
    ) -> Result<ServerProfile, PluginError> {
        match self
            .flavored(FlavorOp::ResolveServer(flavor, version, loader_version))
            .await?
        {
            Flavored::Server(profile) => Ok(profile),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn resolve_client(
        &self,
        flavor: &str,
        version: &str,
        loader_version: Option<&str>,
    ) -> Result<InstanceProfile, PluginError> {
        match self
            .flavored(FlavorOp::ResolveClient(flavor, version, loader_version))
            .await?
        {
            Flavored::Client(profile) => Ok(profile),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn install_plan(
        &self,
        flavor: &str,
        side: Side,
        version: &str,
        loader_version: Option<&str>,
        built: &[String],
    ) -> Result<Vec<PlannedFile>, PluginError> {
        match self
            .flavored(FlavorOp::InstallPlan {
                flavor,
                side,
                version,
                loader_version,
                built,
            })
            .await?
        {
            Flavored::Plan(files) => Ok(files),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn java_releases(&self) -> Result<Vec<JavaRelease>, PluginError> {
        match self.javaed(JavaOp::Releases).await? {
            Javaed::Releases(releases) => Ok(releases),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn java_resolve(
        &self,
        major: i32,
        os: Os,
        arch: Arch,
    ) -> Result<JavaPackage, PluginError> {
        match self.javaed(JavaOp::Resolve(major, os, arch)).await? {
            Javaed::Package(package) => Ok(package),
            _ => Err(mismatch(&self.plugin)),
        }
    }
}

impl Provider {
    pub async fn search(&self, query: &SearchQuery) -> Result<SearchResult, PluginError> {
        match self.contented(ContentOp::Search(query)).await? {
            Contented::Search(result) => Ok(result),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn project(
        &self,
        project: &str,
        kind: Option<ContentKind>,
    ) -> Result<ContentProject, PluginError> {
        match self.contented(ContentOp::Project(project, kind)).await? {
            Contented::Project(project) => Ok(project),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn content_versions(
        &self,
        query: &VersionQuery,
    ) -> Result<Vec<ContentVersion>, PluginError> {
        match self.contented(ContentOp::Versions(query)).await? {
            Contented::Versions(versions) => Ok(versions),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn resolve_url(&self, url: &str) -> Result<Option<UrlRef>, PluginError> {
        match self.contented(ContentOp::ResolveUrl(url)).await? {
            Contented::Url(found) => Ok(found),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn pack_claims(&self, members: &[PackMember]) -> Result<bool, PluginError> {
        match self.packed(PackOp::Claims(members)).await? {
            Packed::Claims(claimed) => Ok(claimed),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn pack_read(&self, members: &[PackMember]) -> Result<PackRead, PluginError> {
        match self.packed(PackOp::Read(members)).await? {
            Packed::Read(read) => Ok(*read),
            _ => Err(mismatch(&self.plugin)),
        }
    }

    pub async fn pack_write(&self, query: &WriteQuery) -> Result<PackWritten, PluginError> {
        match self.packed(PackOp::Write(query)).await? {
            Packed::Write(written) => Ok(written),
            _ => Err(mismatch(&self.plugin)),
        }
    }
}

fn mismatch(plugin: &str) -> PluginError {
    PluginError::Failed {
        plugin: plugin.to_owned(),
        source: anyhow::anyhow!("the provider answered another call"),
    }
}

pub(super) struct Hosted {
    observer: Arc<dyn Providers>,
    plugins: Weak<Plugins>,
    told: Mutex<HashMap<String, Arc<Guest>>>,
}

impl Plugins {
    pub fn provide(self: &Arc<Self>, providers: Arc<dyn Providers>) {
        let hosted = Hosted {
            observer: providers,
            plugins: Arc::downgrade(self),
            told: Mutex::default(),
        };
        if self.hosted.set(hosted).is_err() {
            tracing::warn!("the provider observer was already set");
        }
        self.sync_providers();
    }

    // Runs when a change ends, so it never sees a plugin half started.
    pub(super) fn sync_providers(&self) {
        let Some(hosted) = self.hosted.get() else {
            return;
        };
        let wanted: Vec<Arc<Guest>> = self
            .slots()
            .iter()
            .filter_map(|slot| match &slot.kind {
                Kind::Guest(guest)
                    if slot.state == PluginState::Enabled && !guest.offers().none() =>
                {
                    Some(guest.clone())
                }
                _ => None,
            })
            .collect();
        let mut told = hosted.told.lock().unwrap_or_else(PoisonError::into_inner);
        let gone: Vec<String> = told
            .iter()
            .filter(|(id, held)| {
                !wanted
                    .iter()
                    .any(|now| now.id == **id && Arc::ptr_eq(now, held))
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in gone {
            told.remove(&id);
            hosted.observer.withdrawn(&id);
            tracing::info!(plugin = id, "plugin no longer offers providers");
        }
        for guest in wanted {
            if told.contains_key(&guest.id) {
                continue;
            }
            let Some(loaded) = guest.loaded.as_ref() else {
                continue;
            };
            let provider = Provider {
                plugins: hosted.plugins.clone(),
                plugin: guest.id.clone(),
                policy: Arc::new(loaded.policy()),
            };
            let offers = guest.offers();
            if !offers.flavors.is_empty() {
                hosted.observer.flavors(provider.clone(), offers.flavors);
            }
            if let Some(id) = offers.java {
                hosted.observer.java(provider.clone(), id);
            }
            if let Some(source) = offers.source {
                hosted.observer.source(provider.clone(), source);
            }
            if let Some(pack) = offers.pack {
                hosted.observer.pack(provider, pack);
            }
            tracing::info!(plugin = guest.id, "plugin offers providers");
            told.insert(guest.id.clone(), guest);
        }
    }

    pub(super) async fn describe(
        &self,
        sandbox: &Sandbox,
        guest: &Guest,
        loaded: &Loaded,
    ) -> Result<(), SandboxError> {
        let mut offers = Offers::default();
        if loaded.exports(crate::api::game::FLAVOR_PROVIDER) && loaded.holds(FLAVOR_PROVIDE) {
            match sandbox
                .flavor(loaded, Chain::default(), FlavorOp::Declare)
                .await
            {
                Ok(Flavored::Declared(flavors)) => offers.flavors = flavors,
                Ok(_) => {}
                Err(error @ SandboxError::TrapLimit(_)) => return Err(error),
                Err(error) => {
                    tracing::warn!(plugin = guest.id, %error, "flavors not declared")
                }
            }
        }
        if loaded.exports(crate::api::game::JAVA_PROVIDER) && loaded.holds(JAVA_PROVIDE) {
            match sandbox.java(loaded, Chain::default(), JavaOp::Id).await {
                Ok(Javaed::Id(id)) => offers.java = Some(id),
                Ok(_) => {}
                Err(error @ SandboxError::TrapLimit(_)) => return Err(error),
                Err(error) => tracing::warn!(plugin = guest.id, %error, "Java provider not named"),
            }
        }
        if loaded.exports(CONTENT_PROVIDER) && loaded.holds(CONTENT_PROVIDE) {
            match sandbox
                .content(loaded, Chain::default(), ContentOp::Info)
                .await
            {
                Ok(Contented::Info(decl)) => offers.source = Some(decl),
                Ok(_) => {}
                Err(error @ SandboxError::TrapLimit(_)) => return Err(error),
                Err(error) => {
                    tracing::warn!(plugin = guest.id, %error, "content source not declared")
                }
            }
        }
        if loaded.exports(PACK_PROVIDER) && loaded.holds(PACK_PROVIDE) {
            match sandbox.pack(loaded, Chain::default(), PackOp::Info).await {
                Ok(Packed::Info(decl)) => offers.pack = Some(decl),
                Ok(_) => {}
                Err(error @ SandboxError::TrapLimit(_)) => return Err(error),
                Err(error) => {
                    tracing::warn!(plugin = guest.id, %error, "pack format not declared")
                }
            }
        }
        guest.set_offers(offers);
        Ok(())
    }

    pub(super) async fn redescribe(&self, guest: &Guest) {
        if let (Some(_), Some(loaded), Ok(sandbox)) = (
            self.running(&guest.id),
            guest.loaded.as_ref(),
            self.sandbox(),
        ) {
            if let Err(error) = self.describe(sandbox, guest, loaded).await {
                self.failed(&guest.id, error);
            }
        }
    }

    /// The hosts an enabled plugin was granted, for a download made on its behalf.
    pub fn policy_of(&self, plugin: &str) -> Option<Arc<Policy>> {
        self.running(plugin)
            .map(|(_, loaded)| Arc::new(loaded.policy()))
    }

    // Counts as running, so the plugin cannot be disabled under the call.
    fn begin(&self, id: &str) -> Result<(Loaded, Entry), PluginError> {
        let entry = self.running.enter(id);
        let (_, loaded) = self
            .running(id)
            .ok_or_else(|| PluginError::NotEnabled(id.to_owned()))?;
        Ok((loaded, entry))
    }

    async fn flavored(&self, id: &str, op: FlavorOp<'_>) -> Result<Flavored, PluginError> {
        let (loaded, mut entry) = self.begin(id)?;
        let sandbox = self.sandbox()?;
        let outcome = tokio::select! {
            outcome = sandbox.flavor(&loaded, Chain::calling(), op) => outcome,
            () = entry.halted() => Err(SandboxError::Stopped),
        };
        outcome.map_err(|source| self.failed(id, source))
    }

    async fn javaed(&self, id: &str, op: JavaOp) -> Result<Javaed, PluginError> {
        let (loaded, mut entry) = self.begin(id)?;
        let sandbox = self.sandbox()?;
        let outcome = tokio::select! {
            outcome = sandbox.java(&loaded, Chain::calling(), op) => outcome,
            () = entry.halted() => Err(SandboxError::Stopped),
        };
        outcome.map_err(|source| self.failed(id, source))
    }

    async fn contented(&self, id: &str, op: ContentOp<'_>) -> Result<Contented, PluginError> {
        let (loaded, mut entry) = self.begin(id)?;
        let sandbox = self.sandbox()?;
        let outcome = tokio::select! {
            outcome = sandbox.content(&loaded, Chain::calling(), op) => outcome,
            () = entry.halted() => Err(SandboxError::Stopped),
        };
        outcome.map_err(|source| self.failed(id, source))
    }

    async fn packed(&self, id: &str, op: PackOp<'_>) -> Result<Packed, PluginError> {
        let (loaded, mut entry) = self.begin(id)?;
        let sandbox = self.sandbox()?;
        let outcome = tokio::select! {
            outcome = sandbox.pack(&loaded, Chain::calling(), op) => outcome,
            () = entry.halted() => Err(SandboxError::Stopped),
        };
        outcome.map_err(|source| self.failed(id, source))
    }
}
