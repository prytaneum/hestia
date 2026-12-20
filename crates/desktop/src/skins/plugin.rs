use minecraft::skins::Skins;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::commands;

pub fn plugin(skins: Skins) -> TauriPlugin<Wry> {
    Builder::new("skins")
        .invoke_handler(tauri::generate_handler![
            commands::wardrobe,
            commands::read_texture,
            commands::add_skin,
            commands::update_skin,
            commands::equip_skin,
            commands::remove_skin,
            commands::set_cape,
        ])
        .setup(move |app, _| {
            app.manage(skins);
            Ok(())
        })
        .build()
}
