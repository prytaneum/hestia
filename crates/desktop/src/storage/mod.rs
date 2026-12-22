mod commands;
mod daemon;
mod plugin;
mod relocation;
mod scheduled;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use common::error::ErrorPayload;
use storage::relocate::{self, RelocateMode};
use storage::{
    Bootstrap, BuildKind, HOME_ENV, HomeLock, Layout, Pending, Platform, Roots, Source,
    StorageError,
};
use tauri::{AppHandle, Manager};

pub use commands::StorageInfo;
pub use plugin::plugin;
pub use relocation::MoveStatus;
use relocation::Relocation;
use scheduled::Scheduled;

pub enum Boot {
    Ready(Layout),
    Relocating,
}

pub struct Storage {
    roots: Roots,
    home: PathBuf,
    source: Source,
    relocation: Option<Arc<Relocation>>,
    scheduled: Mutex<Option<Scheduled>>,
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
            scheduled: Mutex::new(None),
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
        scheduled: Mutex::new(None),
        _lock: Some(lock),
    });
    Ok(Boot::Ready(layout))
}

impl Storage {
    pub fn roots(&self) -> &Roots {
        &self.roots
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    fn scheduled(&self) -> Option<Scheduled> {
        self.scheduled
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    async fn relocate(&self, target: &Path, mode: RelocateMode) -> Result<(), ErrorPayload> {
        if self.source == Source::Env {
            return Err(StorageError::EnvOverride.into());
        }
        relocate::validate_target(&self.home, target, mode)?;
        let next = match mode {
            RelocateMode::Switch => target,
            RelocateMode::Move => self.home.as_path(),
        };
        let paused = if storage::current(&self.roots)?.home == next {
            false
        } else {
            daemon::pause(&self.roots).await?
        };
        let scheduled = self.schedule(target, mode);
        let resumed = daemon::resume(&self.roots, paused).await;
        scheduled?;
        resumed.map_err(|error| StorageError::DaemonRestart(error.to_string()).into())
    }

    fn schedule(&self, target: &Path, mode: RelocateMode) -> Result<(), StorageError> {
        let mut bootstrap = Bootstrap::read(&self.roots.bootstrap())?;
        match mode {
            RelocateMode::Switch => {
                bootstrap.home = self.roots.pointer(target);
                bootstrap.pending = None;
            }
            RelocateMode::Move => {
                bootstrap.home = self.roots.pointer(&self.home);
                bootstrap.pending = Some(Pending::Move {
                    from: self.home.clone(),
                    to: target.to_owned(),
                });
            }
        }
        bootstrap.write(&self.roots.bootstrap())?;
        *self
            .scheduled
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Scheduled {
            to: target.to_owned(),
            mode,
        });
        tracing::info!(target = %target.display(), ?mode, "relocation scheduled for next start");
        Ok(())
    }
}
