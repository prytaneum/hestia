pub const SERVERS_MANIFEST: &str = r#"
[permissions."servers:console"]
optional = true
[permissions."servers:restore"]
optional = true
[permissions."servers:files-read"]
paths = ["mods", "config/app.toml"]
[permissions."servers:files"]
paths = ["mods"]
[permissions."servers:patch"]
jvm = ["-Xmx", "-XX:MaxGCPauseMillis"]
"#;

pub const SERVERS_COMMANDS: &[&str] = &[
    "status",
    "save-restart-task",
    "save-command-task",
    "save-backup-task",
    "backup",
    "restore",
    "say",
    "files-ok",
    "files-outside",
    "files-escape",
    "files-secret",
];
