mod artwork;
mod auth;
pub mod bindings;
mod command;
mod content;
mod daemon;
mod game;
mod instance;
mod java;
mod logging;
mod multiplayer;
mod presence;
mod ring;
mod server;
mod skins;
mod storage;

use common::download::Downloader;
use minecraft::artwork::LauncherArt;
use minecraft::auth::Auth;
use minecraft::content::Content;
use minecraft::install::Installer;
use minecraft::instance::Instances;
use minecraft::java::Java;
use minecraft::loader::Loaders;
use minecraft::profiles::Profiles;
use minecraft::skins::Skins;
use tauri::Manager;

const DOWNLOAD_CONCURRENCY: usize = 16;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::install_panic_hook();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_log::Builder::new().skip_logger().build())
        .plugin(storage::plugin())
        .register_asynchronous_uri_scheme_protocol(
            instance::SCREENSHOT_SCHEME,
            |context, request, responder| {
                instance::serve_screenshot(context.app_handle(), request, responder);
            },
        )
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
            let downloader = Downloader::new(http.clone(), DOWNLOAD_CONCURRENCY);

            let handle = app.handle();
            handle.plugin(java::plugin(Java::new(
                database.clone(),
                http.clone(),
                downloader.clone(),
                java::paths(&layout),
            )))?;
            let game_paths = game::paths(&layout);
            handle.manage(Loaders::new(http.clone(), game_paths.clone()));
            handle.manage(Installer::new(game_paths, downloader.clone()));
            handle.plugin(instance::plugin(Instances::new(
                database.clone(),
                instance::paths(&layout),
            )))?;
            handle.plugin(presence::plugin(database.clone()))?;
            handle.plugin(multiplayer::plugin())?;
            let roots = handle.state::<storage::Storage>().roots().clone();
            handle.plugin(daemon::plugin(client::ContextStore::new(&roots)))?;
            handle.plugin(server::plugin())?;
            handle.plugin(artwork::plugin(LauncherArt::new(
                http.clone(),
                artwork::cache(&layout),
            )))?;
            handle.plugin(content::plugin(Content::new(
                http.clone(),
                downloader,
                content::paths(&layout),
                database.content_sources(),
            )))?;
            handle.plugin(skins::plugin(
                Skins::new(database.clone(), http.clone(), layout.skins()),
                Profiles::new(http.clone()),
            ))?;
            handle.plugin(auth::plugin(Auth::new(database, http)))?;
            tracing::info!("startup complete");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
