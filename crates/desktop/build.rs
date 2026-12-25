use tauri_build::{Attributes, DefaultPermissionRule, InlinedPlugin};

const ARTWORK: &[&str] = &["hero"];

const AUTH: &[&str] = &[
    "login",
    "accounts",
    "active_account",
    "set_active",
    "remove_account",
];

const STORAGE: &[&str] = &[
    "info",
    "size",
    "relocate",
    "reset",
    "move_status",
    "open",
    "restart",
];

const JAVA: &[&str] = &[
    "runtimes",
    "detect",
    "catalog",
    "install",
    "update",
    "install_status",
    "install_dismiss",
    "remove_runtime",
    "updates",
    "add_custom",
    "vendor",
    "set_vendor",
];

const INSTANCE: &[&str] = &[
    "game_versions",
    "loaders",
    "loader_versions",
    "list",
    "get",
    "create",
    "update_instance",
    "set_icon",
    "read_icon",
    "icon_image",
    "duplicate",
    "remove",
    "install_instance",
    "repair",
    "launch",
    "quick_play_support",
    "recent_plays",
    "stop",
    "status",
    "dismiss",
    "logs",
    "usage",
    "open_folder",
    "install_pack",
    "import_pack",
    "pack",
    "pack_update",
    "update_pack",
    "unlink_pack",
    "import_sources",
    "import_candidates",
    "import_instance",
    "export_formats",
    "export_tree",
    "export_instance",
    "reveal_export",
    "screenshots",
    "remove_screenshot",
    "copy_screenshot",
    "reveal_screenshot",
    "sync_status",
    "sync_sources",
    "enable_sync",
    "disable_sync",
    "instance_sync",
    "set_instance_sync",
    "shared_options",
    "set_shared_option",
    "set_option_synced",
];

const CONTENT: &[&str] = &[
    "providers",
    "search",
    "categories",
    "project_details",
    "versions",
    "content_kinds",
    "list_content",
    "install_content",
    "import_file",
    "toggle",
    "track_content",
    "remove_file",
    "content_updates",
    "worlds",
    "remove_world",
    "backup_world",
    "open_content_folder",
    "set_provider_key",
    "share_provider_key",
];

const DAEMON: &[&str] = &[
    "daemon_status",
    "start_daemon",
    "restart_daemon",
    "daemon_binary",
    "set_daemon_binary",
    "daemon_autostart",
    "set_daemon_autostart",
    "remotes",
    "connect_remote",
    "disconnect_remote",
    "retry_remote",
    "request",
];

const SERVER: &[&str] = &[
    "open_server_folder",
    "import_server_content",
    "create_server_from_pack",
    "inspect_server_pack",
    "import_server_pack",
    "inspect_server",
    "import_server",
    "upload_server_file",
    "download_server_file",
    "download_server_files",
    "download_server_world",
    "download_server_backup",
    "read_server_file",
    "set_server_icon",
    "write_server_file",
    "open_console",
    "send_console",
    "watch_stats",
    "close_stream",
];

const MULTIPLAYER: &[&str] = &[
    "saved_servers",
    "add_server",
    "update_server",
    "remove_server",
];

const PRESENCE: &[&str] = &["presence", "set_presence"];

const SKINS: &[&str] = &[
    "wardrobe",
    "read_texture",
    "add_skin",
    "update_skin",
    "equip_skin",
    "remove_skin",
    "set_cape",
    "find_player",
    "player_look",
];

fn inlined(commands: &'static [&'static str]) -> InlinedPlugin {
    InlinedPlugin::new()
        .commands(commands)
        .default_permission(DefaultPermissionRule::AllowAllCommands)
}

fn main() {
    tauri_build::try_build(
        Attributes::new()
            .plugin("artwork", inlined(ARTWORK))
            .plugin("auth", inlined(AUTH))
            .plugin("storage", inlined(STORAGE))
            .plugin("java", inlined(JAVA))
            .plugin("instance", inlined(INSTANCE))
            .plugin("content", inlined(CONTENT))
            .plugin("multiplayer", inlined(MULTIPLAYER))
            .plugin("daemon", inlined(DAEMON))
            .plugin("server", inlined(SERVER))
            .plugin("presence", inlined(PRESENCE))
            .plugin("skins", inlined(SKINS)),
    )
    .expect("failed to run tauri-build");
}
