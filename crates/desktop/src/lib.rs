mod auth;
mod command;
mod storage;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let storage::Boot::Ready(layout) = storage::boot(app.handle())? else {
                return Ok(());
            };

            let database = tauri::async_runtime::block_on(db::Database::open(&layout.db()))?;
            let http = common::http::client()?;

            app.manage(minecraft::auth::Auth::new(database, http));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            auth::commands::auth_login,
            auth::commands::auth_accounts,
            auth::commands::auth_active_account,
            auth::commands::auth_set_active,
            auth::commands::auth_remove,
            storage::commands::storage_info,
            storage::commands::storage_size,
            storage::commands::storage_relocate,
            storage::commands::storage_reset,
            storage::commands::storage_move_status,
            storage::commands::storage_open,
            storage::commands::storage_restart,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
