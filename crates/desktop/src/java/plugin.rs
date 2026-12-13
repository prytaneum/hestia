use minecraft::java::Java;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::{Installs, commands};

pub fn plugin(java: Java) -> TauriPlugin<Wry> {
    Builder::new("java")
        .invoke_handler(tauri::generate_handler![
            commands::runtimes,
            commands::detect,
            commands::catalog,
            commands::install,
            commands::update,
            commands::install_status,
            commands::install_dismiss,
            commands::remove_runtime,
            commands::updates,
            commands::add_custom,
            commands::vendor,
            commands::set_vendor,
        ])
        .setup(move |app, _| {
            app.manage(java);
            app.manage(Installs::default());
            Ok(())
        })
        .build()
}
