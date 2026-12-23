use client::{ContextStore, LocalDaemon};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::gateway::Gateway;
use super::{Remotes, commands};

pub fn plugin(store: ContextStore) -> TauriPlugin<Wry> {
    Builder::new("daemon")
        .invoke_handler(tauri::generate_handler![
            commands::daemon_status,
            commands::start_daemon,
            commands::restart_daemon,
            commands::daemon_binary,
            commands::set_daemon_binary,
            commands::daemon_autostart,
            commands::set_daemon_autostart,
            commands::remotes,
            commands::connect_remote,
            commands::disconnect_remote,
            commands::retry_remote,
            commands::request,
        ])
        .setup(move |app, _| {
            let local = LocalDaemon::new(&store);
            app.manage(Gateway::new());
            app.manage(local.clone());
            app.manage(Remotes::new(store, local));
            if let Err(error) = app.state::<Remotes>().sync(app) {
                tracing::warn!(%error, "failed to read the connected remotes");
            }
            Ok(())
        })
        .build()
}
