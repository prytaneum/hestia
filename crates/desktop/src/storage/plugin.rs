use tauri::Wry;
use tauri::plugin::{Builder, TauriPlugin};

use super::commands;

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("storage")
        .invoke_handler(tauri::generate_handler![
            commands::info,
            commands::size,
            commands::relocate,
            commands::reset,
            commands::move_status,
            commands::open,
            commands::restart,
        ])
        .build()
}
