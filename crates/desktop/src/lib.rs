mod auth;
mod command;
mod logging;
mod storage;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::install_panic_hook();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_log::Builder::new().skip_logger().build())
        .setup(|app| {
            let log_dir = app.path().app_log_dir()?;
            if let Err(error) = logging::init(&log_dir) {
                eprintln!("failed to start logging in {}: {error}", log_dir.display());
            }

            let storage::Boot::Ready(layout) = storage::boot(app.handle())? else {
                return Ok(());
            };

            let database = tauri::async_runtime::block_on(db::Database::open(&layout.db()))?;
            let http = common::http::client()?;

            app.manage(minecraft::auth::Auth::new(database, http));
            tracing::info!("startup complete");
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
