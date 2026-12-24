use tauri::plugin::{Builder, TauriPlugin};
use tauri::webview::PageLoadEvent;
use tauri::{Manager, Wry};

use super::streams::Streams;
use super::{commands, console, stats};

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("server")
        .invoke_handler(tauri::generate_handler![
            commands::open_server_folder,
            commands::import_server_content,
            commands::create_server_from_pack,
            commands::inspect_server_pack,
            commands::import_server_pack,
            commands::inspect_server,
            commands::import_server,
            commands::upload_server_file,
            commands::download_server_file,
            commands::download_server_files,
            commands::download_server_world,
            commands::download_server_backup,
            commands::read_server_file,
            commands::set_server_icon,
            commands::write_server_file,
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
