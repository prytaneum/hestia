#[cfg(all(feature = "isolation", not(debug_assertions)))]
compile_error!("the `isolation` probe is test-only and must not be built in release");

mod bridge;
mod commands;
mod frame;
mod proxy;
mod token;
mod webview;

use bridge::Bridge;
#[cfg(feature = "isolation")]
use frame::probe;
use frame::{navigation, watchdog};
use tauri::Manager;
use token::ImageToken;
use webview::{console, cors, restart};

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
    let image_token = ImageToken::generate().expect("the OS random source is unavailable");
    tauri::Builder::default()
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
        .plugin(navigation::guard())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .register_asynchronous_uri_scheme_protocol(proxy::SCHEME, proxy::serve)
        .register_asynchronous_uri_scheme_protocol(frame::SCHEME, frame::serve)
        .manage(Bridge::default())
        .manage(image_token)
        .manage(watchdog::FrameWatch::default())
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Focused(true)) {
                watchdog::window_focused(window.app_handle());
            }
        })
        .manage(commands::open::PendingArchive::default())
        .setup(|app| {
            if is_quit_signal(&std::env::args().collect::<Vec<_>>()) {
                app.handle().exit(0);
                return Ok(());
            }
            if let Some(main) = app.get_webview_window("main") {
                cors::trust_dev_page(&main);
                restart::arm(&main);
            }
            watchdog::start(app.handle().clone());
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
            commands::inspector::open_inspector,
            commands::open::pending_archive,
            token::image_token,
            watchdog::frame_shown,
            watchdog::frame_visible,
            watchdog::frame_beat,
            watchdog::frame_hung,
            commands::opener::open_path,
            commands::opener::open_url,
            commands::splash::splash_state,
            commands::splash::splash_stage,
            commands::diagnostics::log_write,
            commands::diagnostics::crash_report,
            #[cfg(feature = "isolation")]
            probe::canary,
            #[cfg(feature = "isolation")]
            probe::canary_count,
            #[cfg(feature = "isolation")]
            probe::image_probe_count,
            #[cfg(feature = "isolation")]
            probe::refused_navigation_count
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
