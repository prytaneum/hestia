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
