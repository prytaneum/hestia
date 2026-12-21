use minecraft::artwork::LauncherArt;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::commands;

pub fn plugin(art: LauncherArt) -> TauriPlugin<Wry> {
    Builder::new("artwork")
        .invoke_handler(tauri::generate_handler![commands::hero])
        .setup(move |app, _| {
            app.manage(art);
            Ok(())
        })
        .build()
}
