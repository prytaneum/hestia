use minecraft::instance::Instances;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::{Processes, commands, export, import, screenshots, sync};

pub fn plugin(instances: Instances) -> TauriPlugin<Wry> {
    Builder::new("instance")
        .invoke_handler(tauri::generate_handler![
            commands::game_versions,
            commands::loaders,
            commands::loader_versions,
            commands::list,
            commands::get,
            commands::create,
            commands::update_instance,
            commands::set_icon,
            commands::read_icon,
            commands::icon_image,
            commands::duplicate,
            commands::remove,
            commands::install_instance,
            commands::repair,
            commands::launch,
            commands::quick_play_support,
            commands::recent_plays,
            commands::stop,
            commands::status,
            commands::dismiss,
            commands::logs,
            commands::usage,
            commands::open_folder,
            commands::install_pack,
            commands::import_pack,
            commands::pack,
            commands::pack_update,
            commands::update_pack,
            commands::unlink_pack,
            import::import_sources,
            import::import_candidates,
            import::import_instance,
            export::export_formats,
            export::export_tree,
            export::export_instance,
            export::reveal_export,
            screenshots::screenshots,
            screenshots::remove_screenshot,
            screenshots::copy_screenshot,
            screenshots::reveal_screenshot,
            sync::sync_status,
            sync::sync_sources,
            sync::enable_sync,
            sync::disable_sync,
            sync::instance_sync,
            sync::set_instance_sync,
            sync::shared_options,
            sync::set_shared_option,
            sync::set_option_synced,
        ])
        .setup(move |app, _| {
            app.manage(instances);
            app.manage(Processes::default());
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                app.state::<Instances>().sync_idle().await;
            });
            Ok(())
        })
        .build()
}
