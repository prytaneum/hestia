use client::{ClientError, ContextStore, LocalDaemon};
use storage::{HomeLock, Layout, Roots, StorageError};

pub async fn pause(roots: &Roots) -> Result<bool, ClientError> {
    let stopped = daemon(roots).stop().await?;
    if stopped {
        tracing::info!("daemon stopped for a home change");
    }
    Ok(stopped)
}

pub async fn resume(roots: &Roots, was_running: bool) -> Result<(), ClientError> {
    if !was_running {
        return Ok(());
    }
    match daemon(roots).start().await {
        Ok(_) => {
            tracing::info!("daemon restarted after a home change");
            Ok(())
        }
        Err(error) => {
            tracing::warn!(%error, "failed to restart the daemon after a home change");
            Err(error)
        }
    }
}

pub fn hold(roots: &Roots) -> Result<HomeLock, StorageError> {
    HomeLock::acquire_daemon(&Layout::new(storage::current(roots)?.home))
}

fn daemon(roots: &Roots) -> LocalDaemon {
    LocalDaemon::new(&ContextStore::new(roots))
}
