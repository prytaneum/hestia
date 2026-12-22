use client::LocalDaemon;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::{commands, events};

pub fn plugin(daemon: LocalDaemon) -> TauriPlugin<Wry> {
    Builder::new("daemon")
        .invoke_handler(tauri::generate_handler![
            commands::daemon_status,
            commands::start_daemon,
            commands::daemon_autostart,
            commands::set_daemon_autostart,
        ])
        .setup(move |app, _| {
            app.manage(daemon);
            tauri::async_runtime::spawn(events::forward(app.clone()));
            Ok(())
        })
        .build()
}
