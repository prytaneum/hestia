#[cfg(all(feature = "isolation", not(debug_assertions)))]
compile_error!("the `isolation` fixture is test-only and must not be built in release");

mod bridge;
mod commands;
mod console;
#[cfg(feature = "isolation")]
mod fixture;
mod frame;
mod origin;
mod proxy;

use bridge::Bridge;
use tauri::Manager;

/// Start the daemon unless one is running, and return without opening a window.
pub fn start_daemon() -> std::process::ExitCode {
    let started = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())
        .and_then(|runtime| {
            runtime
                .block_on(client::Client::start())
                .map_err(|e| e.to_string())
        });
    match started {
        Ok(_) => {
            tracing::info!("daemon started without the shell");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!(%error, "cannot start the daemon");
            std::process::ExitCode::FAILURE
        }
    }
}

fn is_quit_signal(argv: &[String]) -> bool {
    argv.iter().any(|arg| arg == common::app::DESKTOP_QUIT_ARG)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        // Single-instance must be registered first: a second launch (e.g. the
        // tray's left-click) hands its args to the running instance and exits,
        // and we surface the existing window instead of opening another.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if is_quit_signal(&argv) {
                tracing::info!("quit requested by a second instance");
                app.exit(0);
                return;
            }
            tracing::info!(?argv, "second instance; focusing the open window");
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            if let Some(path) = commands::open::archive_from(&argv) {
                commands::open::deliver(app, path);
            }
        }))
        // Links open through `commands::opener`; the plugin's click handler
        // would route them past it.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .register_asynchronous_uri_scheme_protocol(proxy::SCHEME, proxy::serve)
        .register_asynchronous_uri_scheme_protocol(frame::SCHEME, frame::serve);
    #[cfg(feature = "isolation")]
    let builder = builder.register_uri_scheme_protocol(fixture::SCHEME, fixture::serve);
    builder
        .manage(Bridge::default())
        .manage(commands::open::PendingArchive::default())
        .setup(|app| {
            if is_quit_signal(&std::env::args().collect::<Vec<_>>()) {
                app.handle().exit(0);
                return Ok(());
            }
            if let Some(main) = app.get_webview_window("main") {
                origin::trust_dev_page(&main);
            }
            console::pipe_to_terminal(app.handle());
            commands::splash::arm(app.handle().clone());
            // A file the app was *launched* with arrives before the webview
            // can listen, so it waits until the webview asks for it.
            if let Some(path) = commands::open::archive_from(&std::env::args().collect::<Vec<_>>())
            {
                app.state::<commands::open::PendingArchive>().set(path);
            }
            tracing::info!(version = common::app::VERSION_LABEL, "desktop shell ready");
            bridge::start(app.handle().clone());
            bridge::watch(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bridge::ipc_call,
            bridge::start_daemon,
            bridge::relaunch_daemon,
            commands::auth::account_login_sisu,
            commands::prefs::prefs_list,
            commands::prefs::prefs_set,
            commands::prefs::prefs_remove,
            commands::icons::icons_allow,
            commands::screenshots::screenshots_allow,
            commands::open::pending_archive,
            commands::opener::open_path,
            commands::opener::open_url,
            commands::splash::splash_state,
            commands::splash::splash_stage,
            commands::diagnostics::log_write,
            commands::diagnostics::crash_report,
            #[cfg(feature = "isolation")]
            fixture::canary,
            #[cfg(feature = "isolation")]
            fixture::canary_count
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
