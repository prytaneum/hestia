use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use proto::java::JavaRelease;
use proto::minecraft::GameVersion;
use proto::plugin::PluginState;
use proto::profile::{InstanceProfile, ServerProfile};

use super::guests::Guest;
use super::running::Entry;
use super::{Kind, Plugins};
use crate::api::game::{
    Arch, FlavorDecl, FlavorOp, Flavored, JavaOp, JavaPackage, Javaed, Os, PlannedFile, Side,
    FLAVOR_PROVIDE, JAVA_PROVIDE,
};
use crate::error::PluginError;
use crate::runtime::{Loaded, Sandbox, SandboxError};
use crate::vetting::Policy;

#[derive(Default, Clone)]
pub(crate) struct Offers {
    flavors: Vec<FlavorDecl>,
    java: Option<String>,
}

impl Offers {
    fn none(&self) -> bool {
        self.flavors.is_empty() && self.java.is_none()
    }
}

/// Called with the registry's plugin list unlocked, so an implementation may call back into
/// the registry only through a [`Provider`].
pub trait Providers: Send + Sync {
    /// Replaces any flavors the plugin offered before.
    fn flavors(&self, provider: Provider, flavors: Vec<FlavorDecl>);

    fn java(&self, provider: Provider, id: String);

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
                hosted.observer.java(provider, id);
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
            match sandbox.flavor(loaded, FlavorOp::Declare).await {
                Ok(Flavored::Declared(flavors)) => offers.flavors = flavors,
                Ok(_) => {}
                Err(error @ SandboxError::TrapLimit(_)) => return Err(error),
                Err(error) => {
                    tracing::warn!(plugin = guest.id, %error, "flavors not declared")
                }
            }
        }
        if loaded.exports(crate::api::game::JAVA_PROVIDER) && loaded.holds(JAVA_PROVIDE) {
            match sandbox.java(loaded, JavaOp::Id).await {
                Ok(Javaed::Id(id)) => offers.java = Some(id),
                Ok(_) => {}
                Err(error @ SandboxError::TrapLimit(_)) => return Err(error),
                Err(error) => tracing::warn!(plugin = guest.id, %error, "Java provider not named"),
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
            outcome = sandbox.flavor(&loaded, op) => outcome,
            () = entry.halted() => Err(SandboxError::Stopped),
        };
        outcome.map_err(|source| self.failed(id, source))
    }

    async fn javaed(&self, id: &str, op: JavaOp) -> Result<Javaed, PluginError> {
        let (loaded, mut entry) = self.begin(id)?;
        let sandbox = self.sandbox()?;
        let outcome = tokio::select! {
            outcome = sandbox.java(&loaded, op) => outcome,
            () = entry.halted() => Err(SandboxError::Stopped),
        };
        outcome.map_err(|source| self.failed(id, source))
    }
}
