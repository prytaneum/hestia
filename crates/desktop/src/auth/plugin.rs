use minecraft::auth::Auth;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::commands;

pub fn plugin(auth: Auth) -> TauriPlugin<Wry> {
    Builder::new("auth")
        .invoke_handler(tauri::generate_handler![
            commands::login,
            commands::accounts,
            commands::active_account,
            commands::set_active,
            commands::remove_account,
        ])
        .setup(move |app, _| {
            app.manage(auth);
            Ok(())
        })
        .build()
}
