use minecraft::content::Content;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::commands;

pub fn plugin(content: Content) -> TauriPlugin<Wry> {
    Builder::new("content")
        .invoke_handler(tauri::generate_handler![
            commands::providers,
            commands::search,
            commands::categories,
            commands::project_details,
            commands::versions,
            commands::content_kinds,
            commands::list_content,
            commands::install_content,
            commands::import_file,
            commands::toggle,
            commands::track_content,
            commands::remove_file,
            commands::content_updates,
            commands::worlds,
            commands::remove_world,
            commands::backup_world,
            commands::open_content_folder,
            commands::set_provider_key,
            commands::share_provider_key,
        ])
        .setup(move |app, _| {
            app.manage(content);
            Ok(())
        })
        .build()
}
