use std::sync::atomic::AtomicBool;
use std::sync::{Arc, PoisonError};

use wasmtime::component::ResourceTable;
use wasmtime_wasi::{FsPerms, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};
use wasmtime_wasi_http::{WasiHttpCtx, WasiHttpCtxView, WasiHttpView};

use super::bindings::hestia::kernel::types;
use super::imports::http::Hooks;
use super::imports::log::PluginLog;
use super::imports::notify::Drawn;
use super::limits::memory::MemoryCap;
use super::limits::pause::Pause;
use super::reach::Reach;
use super::shared::Shared;
use crate::api::Chain;

#[derive(Default)]
pub(super) struct Call {
    pub person: bool,
    pub ui: bool,
    pub job: Option<String>,
    pub cancelled: Arc<AtomicBool>,
    pub locale: Option<String>,
    pub pause: Arc<Pause>,
    pub chain: Chain,
}

pub(crate) struct State {
    pub(super) plugin: String,
    pub(super) online: bool,
    pub(super) connections: usize,
    pub(crate) log: PluginLog,
    pub(super) shared: Shared,
    pub(super) call: Call,
    pub(super) held: Vec<String>,
    pub(super) drawn: Drawn,
    wasi: WasiCtx,
    pub(super) table: ResourceTable,
    pub(super) memory: MemoryCap,
    pub(super) reach: Arc<Reach>,
    http: WasiHttpCtx,
    hooks: Hooks,
}

impl State {
    pub(super) fn new(
        plugin: &str,
        online: bool,
        memory: MemoryCap,
        shared: Shared,
        call: Call,
        reach: Arc<Reach>,
    ) -> Self {
        let mut wasi = WasiCtxBuilder::new();
        wasi.allow_tcp(false)
            .allow_udp(false)
            .allow_ip_name_lookup(false);
        if let Some(dir) = shared.services.data_dir(plugin) {
            let mounted = prepare(&shared, plugin, &dir).and_then(|()| {
                wasi.preopened_dir(&dir, "/data", FsPerms::ReadWrite)
                    .map(drop)
            });
            if let Err(error) = mounted {
                tracing::warn!(plugin, %error, "plugin data directory not mounted");
            }
        }
        State {
            plugin: plugin.to_owned(),
            online,
            connections: 0,
            log: PluginLog::new(plugin, shared.developer.clone()),
            shared,
            call,
            held: Vec::new(),
            drawn: Drawn::default(),
            wasi: wasi.build(),
            table: ResourceTable::new(),
            memory,
            http: WasiHttpCtx::new(),
            hooks: Hooks {
                plugin: plugin.to_owned(),
                online,
                reach: reach.clone(),
            },
            reach,
        }
    }

    pub(crate) fn plugin(&self) -> &str {
        &self.plugin
    }

    pub(crate) fn reach(&self) -> &Reach {
        &self.reach
    }

    pub(crate) fn link(
        &self,
        permission: Option<&'static str>,
        site: (&'static str, &'static str),
    ) -> Result<crate::api::Link, types::PluginError> {
        let calls = self
            .shared
            .calls
            .get()
            .cloned()
            .ok_or(types::PluginError::Unsupported)?;
        Ok(crate::api::Link {
            calls,
            chain: self.call.chain.clone(),
            permission,
            log: self.log.clone(),
            site,
            entries: self.reach.entries.clone(),
            limited: self.call.ui,
        })
    }

    pub(crate) fn link_long(
        &self,
        permission: Option<&'static str>,
        site: (&'static str, &'static str),
    ) -> Result<crate::api::Long, types::PluginError> {
        self.link(permission, site).map(crate::api::Long)
    }
}

fn prepare(shared: &Shared, plugin: &str, dir: &std::path::Path) -> wasmtime::Result<()> {
    let mut mounted = shared
        .mounted
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if !mounted.contains(plugin) {
        std::fs::create_dir_all(dir)?;
        mounted.insert(plugin.to_owned());
    }
    Ok(())
}

impl Drop for State {
    fn drop(&mut self) {
        let mut locks = self
            .shared
            .locks
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for name in self.held.drain(..) {
            locks.remove(&(self.plugin.clone(), name));
        }
    }
}

impl WasiView for State {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl WasiHttpView for State {
    fn http(&mut self) -> WasiHttpCtxView<'_> {
        WasiHttpCtxView {
            ctx: &mut self.http,
            table: &mut self.table,
            hooks: &mut self.hooks,
        }
    }
}

impl types::Host for State {}
