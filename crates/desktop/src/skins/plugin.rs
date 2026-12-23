use minecraft::profiles::Profiles;
use minecraft::skins::Skins;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Wry};

use super::commands;

pub fn plugin(skins: Skins, profiles: Profiles) -> TauriPlugin<Wry> {
    Builder::new("skins")
        .invoke_handler(tauri::generate_handler![
            commands::wardrobe,
            commands::read_texture,
            commands::add_skin,
            commands::update_skin,
            commands::equip_skin,
            commands::remove_skin,
            commands::set_cape,
            commands::find_player,
            commands::player_look,
        ])
        .setup(move |app, _| {
            app.manage(skins);
            app.manage(profiles);
            Ok(())
        })
        .build()
}
