use minecraft::instance::Instances;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::{Processes, commands, screenshots};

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
            commands::remove,
            commands::install_instance,
            commands::repair,
            commands::launch,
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
            screenshots::screenshots,
            screenshots::remove_screenshot,
            screenshots::copy_screenshot,
            screenshots::reveal_screenshot,
        ])
        .setup(move |app, _| {
            app.manage(instances);
            app.manage(Processes::default());
            Ok(())
        })
        .build()
}
