use tauri::Wry;
use tauri::plugin::{Builder, TauriPlugin};

use super::commands;

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("multiplayer")
        .invoke_handler(tauri::generate_handler![
            commands::saved_servers,
            commands::add_server,
            commands::update_server,
            commands::remove_server,
        ])
        .build()
}
