mod flavor;
mod java;
mod pack;
mod source;

use std::sync::Arc;

use kernel::content::{PackDecl, SourceDecl};
use kernel::game::FlavorDecl;
use kernel::{Provider, Providers};

use crate::engine::Engine;

impl Providers for Engine {
    fn flavors(&self, provider: Provider, flavors: Vec<FlavorDecl>) {
        let owner = provider.plugin().to_owned();
        for decl in flavors {
            if !decl.runs_here() {
                tracing::info!(
                    plugin = owner,
                    flavor = decl.id,
                    "flavor does not run on this platform"
                );
                continue;
            }
            let offered = flavor::Hosted::new(provider.clone(), decl);
            if let Err(error) = self.minecraft().register(&owner, Arc::new(offered)) {
                tracing::warn!(plugin = owner, %error, "flavor not registered");
            }
        }
    }

    fn java(&self, provider: Provider, id: String) {
        let owner = provider.plugin().to_owned();
        if let Err(error) = self
            .java()
            .register(&owner, Arc::new(java::Hosted::new(provider, &id)))
        {
            tracing::warn!(plugin = owner, %error, "Java provider not registered");
        }
    }

    fn source(&self, provider: Provider, source: SourceDecl) {
        let owner = provider.plugin().to_owned();
        let offered = source::Hosted::new(provider, source);
        if let Err(error) = self.content().register(&owner, Arc::new(offered)) {
            tracing::warn!(plugin = owner, %error, "content source not registered");
        }
    }

    fn pack(&self, provider: Provider, pack: PackDecl) {
        let owner = provider.plugin().to_owned();
        let offered = pack::Hosted::new(provider, pack);
        if let Err(error) = self.register_pack(&owner, Arc::new(offered)) {
            tracing::warn!(plugin = owner, %error, "pack format not registered");
        }
    }

    fn withdrawn(&self, plugin: &str) {
        let flavors = self.minecraft().unregister(plugin);
        let java = self.java().unregister(plugin);
        let sources = self.content().unregister(plugin);
        let packs = self.unregister_packs(plugin);
        tracing::info!(
            plugin,
            flavors,
            java,
            sources,
            packs,
            "plugin providers withdrawn"
        );
    }
}
