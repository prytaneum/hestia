use db::Database;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::{Presence, commands, sessions};

pub fn plugin(db: Database) -> TauriPlugin<Wry> {
    Builder::new("presence")
        .invoke_handler(tauri::generate_handler![
            commands::presence,
            commands::set_presence,
        ])
        .setup(move |app, _| {
            app.manage(tauri::async_runtime::block_on(Presence::load(db)));
            tauri::async_runtime::spawn(sessions::follow(app.clone()));
            Ok(())
        })
        .build()
}
