//! The launch splash: a small window that reports the app's real boot.
//!
//! The main window is created hidden and revealed the moment every stage of
//! [`Boot`] has finished. The splash is created hidden too and appears only
//! when boot outlasts `SHOW_AFTER`, so reopening the app on a daemon that is
//! already serving opens straight into it. `arm`'s backstop reveals the app if
//! the webview never reports, because a frontend that fails to boot must still
//! leave the user a window rather than an invisible process.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

const SHOW_AFTER: Duration = Duration::from_millis(300);
const FALLBACK: Duration = Duration::from_secs(10);
const WINDOW: &str = "splashscreen";
const EVENT: &str = "hestia:boot";

/// Where the shell is in reaching the daemon. `Done` holds on failure as well:
/// the app then opens on its offline view.
#[derive(Serialize, Clone, Copy, Default, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Daemon {
    #[default]
    Connecting,
    Starting,
    Done,
}

/// The stages the webview reports: its first route has rendered, then the
/// queries that route issued have settled.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Interface,
    Library,
}

/// The boot as the splash renders it; sent whole on every change.
#[derive(Serialize, Clone, Copy, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Boot {
    daemon: Daemon,
    interface: bool,
    library: bool,
}

impl Boot {
    fn finished(&self) -> bool {
        self.daemon == Daemon::Done && self.interface && self.library
    }
}

pub struct Splash {
    started: Instant,
    progress: Mutex<Progress>,
}

#[derive(Default)]
struct Progress {
    boot: Boot,
    revealed: bool,
}

impl Splash {
    fn progress(&self) -> std::sync::MutexGuard<'_, Progress> {
        self.progress.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn arm(app: AppHandle) {
    app.manage(Splash {
        started: Instant::now(),
        progress: Mutex::default(),
    });
    let shower = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(SHOW_AFTER).await;
        show_splash(&shower);
    });
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FALLBACK).await;
        let boot = app.state::<Splash>().progress().boot;
        if claim_reveal(&app) {
            tracing::warn!(?boot, "boot never finished; revealing anyway");
            open_app(&app);
        }
    });
}

pub fn daemon(app: &AppHandle, phase: Daemon) {
    advance(app, |boot| boot.daemon = phase);
}

fn advance(app: &AppHandle, change: impl FnOnce(&mut Boot)) {
    let Some(splash) = app.try_state::<Splash>() else {
        return;
    };
    let mut progress = splash.progress();
    if progress.revealed {
        return;
    }
    change(&mut progress.boot);
    let boot = progress.boot;
    progress.revealed = boot.finished();
    drop(progress);
    if boot.finished() {
        tracing::info!(elapsed = ?splash.started.elapsed(), "boot finished");
        open_app(app);
    } else {
        tracing::debug!(?boot, "boot advanced");
        let _ = app.emit_to(WINDOW, EVENT, boot);
    }
}

fn claim_reveal(app: &AppHandle) -> bool {
    let splash = app.state::<Splash>();
    let mut progress = splash.progress();
    !std::mem::replace(&mut progress.revealed, true)
}

fn show_splash(app: &AppHandle) {
    if app.state::<Splash>().progress().revealed {
        return;
    }
    if let Some(splash) = app.get_webview_window(WINDOW) {
        let _ = splash.show();
    }
}

fn open_app(app: &AppHandle) {
    if let Some(splash) = app.get_webview_window(WINDOW) {
        let _ = splash.close();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }
}

/// The boot so far, for a splash page that loads after earlier changes were
/// emitted.
#[tauri::command]
pub async fn splash_state(app: AppHandle) -> Boot {
    app.state::<Splash>().progress().boot
}

#[tauri::command]
pub async fn splash_stage(app: AppHandle, stage: Stage) {
    advance(&app, |boot| match stage {
        Stage::Interface => boot.interface = true,
        Stage::Library => boot.library = true,
    });
}
