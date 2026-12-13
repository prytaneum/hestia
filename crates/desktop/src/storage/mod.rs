pub mod commands;
mod relocation;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use storage::relocate::{self, RelocateMode};
use storage::{
    Bootstrap, BuildKind, HOME_ENV, HomeLock, Layout, Pending, Platform, Roots, Source,
    StorageError,
};
use tauri::{AppHandle, Manager};

use relocation::Relocation;

pub enum Boot {
    Ready(Layout),
    Relocating,
}

pub struct Storage {
    roots: Roots,
    home: PathBuf,
    source: Source,
    relocation: Option<Arc<Relocation>>,
    _lock: Option<HomeLock>,
}

pub fn boot(app: &AppHandle) -> Result<Boot, Box<dyn std::error::Error>> {
    let exe = std::env::current_exe()?;
    let platform = Platform {
        build: BuildKind::current(),
        exe_dir: exe.parent().map_or_default(Path::to_owned),
        config_dir: app.path().config_dir()?,
        data_dir: app.path().data_dir()?,
    };
    let roots = Roots::new(&platform);
    let bootstrap = Bootstrap::read(&roots.bootstrap())?;
    let env_home = std::env::var_os(HOME_ENV);
    let resolved = storage::resolve(env_home.as_deref(), &bootstrap, &roots)?;
    tracing::info!(home = %resolved.home.display(), source = ?resolved.source, "home resolved");

    if resolved.source != Source::Env
        && let Some(Pending::Move { from, to }) = bootstrap.pending.clone()
    {
        tracing::info!("pending move found");
        let relocation = Arc::new(Relocation::new(from, to));
        let lock = HomeLock::acquire(&Layout::new(relocation.from()))?;
        app.manage(Storage {
            roots: roots.clone(),
            home: resolved.home,
            source: resolved.source,
            relocation: Some(relocation.clone()),
            _lock: None,
        });
        relocation::spawn(app.clone(), relocation, roots, bootstrap, lock);
        return Ok(Boot::Relocating);
    }

    let layout = Layout::new(&resolved.home);
    let lock = layout.open()?;
    app.manage(Storage {
        roots,
        home: resolved.home,
        source: resolved.source,
        relocation: None,
        _lock: Some(lock),
    });
    Ok(Boot::Ready(layout))
}

impl Storage {
    fn relocate(
        &self,
        app: &AppHandle,
        target: &Path,
        mode: RelocateMode,
    ) -> Result<(), StorageError> {
        if self.source == Source::Env {
            return Err(StorageError::EnvOverride);
        }
        relocate::validate_target(&self.home, target, mode)?;

        let mut bootstrap = Bootstrap::read(&self.roots.bootstrap())?;
        match mode {
            RelocateMode::Switch => {
                bootstrap.home = self.roots.pointer(target);
                bootstrap.pending = None;
            }
            RelocateMode::Move => {
                bootstrap.pending = Some(Pending::Move {
                    from: self.home.clone(),
                    to: target.to_owned(),
                });
            }
        }
        bootstrap.write(&self.roots.bootstrap())?;
        tracing::info!(target = %target.display(), ?mode, "relocation scheduled, restarting");
        app.restart()
    }
}
