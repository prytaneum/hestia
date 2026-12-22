use tauri::plugin::{Builder, TauriPlugin};
use tauri::webview::PageLoadEvent;
use tauri::{Manager, Wry};

use super::streams::Streams;
use super::{commands, console, content, stats};

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("server")
        .invoke_handler(tauri::generate_handler![
            commands::software,
            commands::software_game_versions,
            commands::software_versions,
            commands::servers,
            commands::create_server,
            commands::update_server_settings,
            commands::delete_server,
            commands::install_server,
            commands::start_server,
            commands::stop_server,
            commands::restart_server,
            commands::kill_server,
            commands::server_properties,
            commands::set_server_properties,
            commands::disk_usage,
            commands::open_server_folder,
            content::server_content,
            content::server_content_updates,
            content::server_curseforge_key,
            content::install_server_content,
            content::import_server_content,
            content::toggle_server_content,
            content::remove_server_content,
            console::open_console,
            console::send_console,
            stats::watch_stats,
            stats::close_stream,
        ])
        .setup(|app, _| {
            app.manage(Streams::default());
            Ok(())
        })
        .on_page_load(|webview, payload| {
            if payload.event() == PageLoadEvent::Started {
                webview.state::<Streams>().clear();
            }
        })
        .build()
}
