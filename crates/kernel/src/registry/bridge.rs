use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use proto::plugin::PluginFault;
use serde_json::Value;

use super::guests::Guest;
use super::Plugins;
use crate::error::UiFailure;
use crate::grant::Gate;
use crate::runtime::SandboxError;
use crate::wire;

const ARGS_MAX: usize = 256 << 10;

impl Plugins {
    /// The packages a UI module may use and the version of each this registry's tables serve.
    pub fn ui_packages(&self) -> BTreeMap<String, String> {
        wire::ui()
            .versions
            .keys()
            .filter_map(|package| {
                let version = self.table.version(package)?;
                Some((package.clone(), version.to_owned()))
            })
            .collect()
    }

    /// The permission `interface` needs held by the plugin, or the refusal a UI module sees.
    pub(super) fn ui_permitted(&self, guest: &Guest, interface: &str) -> Result<(), PluginFault> {
        match self.table.gate(interface) {
            Gate::Open => Ok(()),
            Gate::Needs(permission) if guest.granted.iter().any(|held| held == permission.name) => {
                Ok(())
            }
            Gate::Needs(permission) => Err(PluginFault::Denied(permission.name.to_owned())),
            Gate::Unknown => Err(PluginFault::Denied(interface.to_owned())),
        }
    }

    /// Runs `function` of a UI interface as the plugin, on the adapter and under the gate a WASM
    /// import has. `args` and the answer are wire JSON. Never logs either.
    pub async fn ui_call(
        &self,
        plugin: &str,
        interface: &str,
        function: &str,
        args: Vec<Value>,
    ) -> Result<Value, UiFailure> {
        let (guest, _) = self.enabled_ui(plugin)?;
        let started = Instant::now();
        let size: usize = args.iter().map(|arg| arg.to_string().len()).sum();
        let outcome = self.call_ui(&guest, interface, function, args, size).await;
        let ms = started.elapsed().as_millis() as u64;
        match &outcome {
            Ok(_) => tracing::debug!(plugin, interface, function, size, ms, "UI call ok"),
            Err(UiFailure::Refused(fault)) => {
                let outcome = serde_json::to_value(fault)
                    .ok()
                    .and_then(|v| v["tag"].as_str().map(str::to_owned));
                tracing::debug!(
                    plugin,
                    interface,
                    function,
                    size,
                    ms,
                    ?outcome,
                    "UI call refused"
                );
            }
            Err(UiFailure::Plugin(_)) => {
                tracing::warn!(plugin, interface, function, size, ms, "UI call failed")
            }
        }
        outcome
    }

    async fn call_ui(
        &self,
        guest: &Arc<Guest>,
        interface: &str,
        function: &str,
        args: Vec<Value>,
        size: usize,
    ) -> Result<Value, UiFailure> {
        if size > ARGS_MAX {
            return Err(PluginFault::Invalid("the arguments are over 256 KiB".into()).into());
        }
        let table = wire::ui();
        if !table.functions.iter().any(|f| f.interface == interface) {
            return Err(PluginFault::Denied(interface.to_owned()).into());
        }
        let Some(function) = table.function(interface, function) else {
            return Err(PluginFault::NotFound(format!("{interface} has no {function}")).into());
        };
        self.ui_permitted(guest, interface)?;
        let args = table
            .args_from_wire(function, &Value::Array(args))
            .map_err(|error| PluginFault::Invalid(error.to_string()))?;
        let value = self
            .sandbox()?
            .call_ui(
                &guest.id,
                guest.reach.clone(),
                function.long,
                (interface, &function.name),
                args,
            )
            .await?;
        Ok(table
            .result_to_wire(function, &value)
            .map_err(|error| PluginFault::Failed(error.to_string()))?)
    }

    /// Asks the plugin's own WASM through `ui-requests`. `entry`, when given, must be in the
    /// plugin's `entries` scope; a plugin with no component or no export answers `unsupported`.
    pub async fn ui_request(
        &self,
        plugin: &str,
        locale: Option<String>,
        entry: Option<String>,
        name: &str,
        args: &str,
    ) -> Result<String, UiFailure> {
        let (guest, _) = self.enabled_ui(plugin)?;
        let Some(loaded) = guest.loaded().cloned() else {
            return Err(PluginFault::Unsupported.into());
        };
        if let Some(entry) = &entry {
            if guest.entries.refused(std::slice::from_ref(entry)).is_some() {
                return Err(PluginFault::Denied("entries".into()).into());
            }
        }
        if args.len() > ARGS_MAX {
            return Err(PluginFault::Invalid("the arguments are over 256 KiB".into()).into());
        }
        let started = Instant::now();
        let answer = self
            .sandbox()?
            .request(&loaded, locale, entry.as_deref(), name, args)
            .await;
        tracing::debug!(
            plugin,
            name,
            size = args.len(),
            ms = started.elapsed().as_millis() as u64,
            ok = answer.is_ok(),
            "UI request answered"
        );
        match answer {
            Ok(text) => Ok(text),
            Err(SandboxError::Unprovided(_)) => Err(PluginFault::Unsupported.into()),
            Err(SandboxError::Guest(error)) => Err(error.into()),
            Err(other) => Err(self.failed(&guest.id, other).into()),
        }
    }
}
