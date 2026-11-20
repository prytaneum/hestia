//! What WASM plugins offer the launcher's rosters. The kernel tells the engine
//! when an enabled plugin offers flavors or a Java distribution and when it no
//! longer does; the engine lists each as `<plugin>.<id>` beside the built-ins.
//! This is the one place a WIT export becomes an engine provider.

mod flavor;
mod java;

use std::sync::Arc;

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

    fn withdrawn(&self, plugin: &str) {
        let flavors = self.minecraft().unregister(plugin);
        let java = self.java().unregister(plugin);
        tracing::info!(plugin, flavors, java, "plugin providers withdrawn");
    }
}
