use tauri_build::{Attributes, DefaultPermissionRule, InlinedPlugin};

fn main() {
    tauri_build::try_build(
        Attributes::new()
            .plugin(
                "auth",
                InlinedPlugin::new()
                    .commands(&[
                        "login",
                        "accounts",
                        "active_account",
                        "set_active",
                        "remove_account",
                    ])
                    .default_permission(DefaultPermissionRule::AllowAllCommands),
            )
            .plugin(
                "storage",
                InlinedPlugin::new()
                    .commands(&[
                        "info",
                        "size",
                        "relocate",
                        "reset",
                        "move_status",
                        "open",
                        "restart",
                    ])
                    .default_permission(DefaultPermissionRule::AllowAllCommands),
            ),
    )
    .expect("failed to run tauri-build");
}
