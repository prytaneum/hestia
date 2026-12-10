use std::sync::Arc;

use proto::plugin::Grant;
use wasmtime::component::{Component, InstancePre};

use super::bindings::exports::hestia::kernel::{
    commands, lifecycle, on_job_done, on_schedule, settings_changed, ui_requests,
};
use super::error::SandboxError;
use super::reach::Reach;
use super::state::State;
use super::{stub, Sandbox};
use crate::entries::Entries;
use crate::vetting::Policy;
use kernel::Denials;

const LIFECYCLE: &str = "hestia:kernel/lifecycle@0.1.0";
const SETTINGS_CHANGED: &str = "hestia:kernel/settings-changed@0.1.0";
const COMMANDS: &str = "hestia:kernel/commands@0.1.0";
const ON_SCHEDULE: &str = "hestia:kernel/on-schedule@0.1.0";
const ON_JOB_DONE: &str = "hestia:kernel/on-job-done@0.1.0";
const UI_REQUESTS: &str = "hestia:kernel/ui-requests@0.1.0";

#[derive(Clone)]
pub struct Loaded {
    pub(super) plugin: String,
    pub(super) pre: InstancePre<State>,
    pub(super) reach: Arc<Reach>,
    pub(super) lifecycle: Option<lifecycle::GuestIndices>,
    pub(super) settings_changed: Option<settings_changed::GuestIndices>,
    pub(super) commands: Option<commands::GuestIndices>,
    pub(super) on_schedule: Option<on_schedule::GuestIndices>,
    pub(super) on_job_done: Option<on_job_done::GuestIndices>,
    pub(super) ui_requests: Option<ui_requests::GuestIndices>,
}

pub struct Opened {
    plugin: String,
    component: Component,
}

impl Loaded {
    pub(crate) fn exports(&self, interface: &str) -> bool {
        self.pre
            .component()
            .get_export_index(None, interface)
            .is_some()
    }

    pub(crate) fn policy(&self) -> Policy {
        self.reach.policy.clone()
    }

    pub(crate) fn holds(&self, permission: &str) -> bool {
        self.reach.holds(permission)
    }

    pub(crate) fn provides_on_schedule(&self) -> bool {
        self.on_schedule.is_some()
    }
}

impl Sandbox {
    /// The caller passes the bytes it checked, so what runs is what was approved.
    pub async fn open(&self, plugin: &str, wasm: Vec<u8>) -> Result<Opened, SandboxError> {
        let (engine, cache, id) = (self.engine.clone(), self.cache.clone(), plugin.to_owned());
        let component = tokio::task::spawn_blocking(move || cache.component(&engine, &id, &wasm))
            .await
            .map_err(|error| SandboxError::Load(wasmtime::format_err!("{error}")))??;
        Ok(Opened {
            plugin: plugin.to_owned(),
            component,
        })
    }

    /// A denied import the sandbox cannot answer (`grant::deniable`) fails the load, as does a
    /// malformed export. Calls reach only what `grant` lists and the `entries` held now.
    pub fn link(
        &self,
        opened: &Opened,
        denials: &Denials,
        grant: &Grant,
        entries: Entries,
    ) -> Result<Loaded, SandboxError> {
        if let Some((import, permission)) = denials
            .iter()
            .find(|(name, _)| !kernel::grant::deniable(name))
        {
            return Err(SandboxError::Load(wasmtime::format_err!(
                "'{import}' needs '{permission}', which is not granted"
            )));
        }
        let component = &opened.component;
        let mut linker = self.linker.clone();
        stub::link_denials(&mut linker, &self.engine, component, denials)?;
        let pre = linker
            .instantiate_pre(component)
            .map_err(SandboxError::Load)?;
        crate::api::check_exports(component, &pre)?;
        let lifecycle = guest_export(component, LIFECYCLE, &pre, lifecycle::GuestIndices::new)?;
        let settings_changed = guest_export(
            component,
            SETTINGS_CHANGED,
            &pre,
            settings_changed::GuestIndices::new,
        )?;
        let commands = guest_export(component, COMMANDS, &pre, commands::GuestIndices::new)?;
        let on_schedule =
            guest_export(component, ON_SCHEDULE, &pre, on_schedule::GuestIndices::new)?;
        let on_job_done =
            guest_export(component, ON_JOB_DONE, &pre, on_job_done::GuestIndices::new)?;
        let ui_requests =
            guest_export(component, UI_REQUESTS, &pre, ui_requests::GuestIndices::new)?;
        tracing::info!(
            plugin = opened.plugin,
            lifecycle = lifecycle.is_some(),
            settings_changed = settings_changed.is_some(),
            commands = commands.is_some(),
            on_schedule = on_schedule.is_some(),
            on_job_done = on_job_done.is_some(),
            ui_requests = ui_requests.is_some(),
            denied = denials.len(),
            "component loaded"
        );
        let mut reach = Reach::of(grant);
        reach.entries = entries;
        Ok(Loaded {
            plugin: opened.plugin.clone(),
            pre,
            reach: Arc::new(reach),
            lifecycle,
            settings_changed,
            commands,
            on_schedule,
            on_job_done,
            ui_requests,
        })
    }

    pub async fn load(&self, plugin: &str, wasm: Vec<u8>) -> Result<Loaded, SandboxError> {
        self.link(
            &self.open(plugin, wasm).await?,
            &Denials::new(),
            &Grant::default(),
            Entries::default(),
        )
    }
}

/// The indices of an export the component has, checked against its type.
pub(crate) fn guest_export<T>(
    component: &Component,
    interface: &str,
    pre: &InstancePre<State>,
    indices: fn(&InstancePre<State>) -> wasmtime::Result<T>,
) -> Result<Option<T>, SandboxError> {
    match component.get_export_index(None, interface) {
        Some(_) => indices(pre).map(Some).map_err(SandboxError::Load),
        None => Ok(None),
    }
}
