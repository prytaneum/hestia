use std::sync::Arc;

use async_trait::async_trait;
use host::content::InstallCheck;
use host::vetting::Policy;
use host::{Chain, Plugins};
use kernel::vetting::Hosts;
use proto::error::ErrorInfo;
use proto::warning::WarningInfo;

pub(super) struct Gate {
    plugins: Arc<Plugins>,
    chain: Chain,
}

impl Gate {
    pub(super) fn new(plugins: Arc<Plugins>, chain: Chain) -> Self {
        Gate { plugins, chain }
    }
}

#[async_trait]
impl engine::InstallGate for Gate {
    async fn permit(&self, check: InstallCheck) -> Result<Vec<WarningInfo>, ErrorInfo> {
        let entry = check.entry.entry.clone();
        let hooked = self
            .plugins
            .before_content_install(check, &self.chain)
            .await;
        if let Some(vetoed) = hooked.vetoed {
            tracing::info!(entry, plugin = %vetoed.plugin, "install vetoed by a plugin");
            return Err(ErrorInfo::HookVetoed {
                plugin: vetoed.plugin,
                hook: "before-content-install".into(),
                reason: vetoed.reason,
            });
        }
        Ok(hooked
            .warnings
            .into_iter()
            .map(|warned| WarningInfo::ContentInstallWarned {
                plugin: warned.plugin,
                detail: warned.detail,
            })
            .collect())
    }

    fn direct_policy(&self) -> Option<Arc<Policy>> {
        let caller = self.chain.caller()?;
        Some(
            self.plugins
                .policy_of(caller)
                .unwrap_or_else(|| Arc::new(Policy::new(Hosts::none()))),
        )
    }
}
