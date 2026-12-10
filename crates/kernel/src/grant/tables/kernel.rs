use proto::plugin::{ScopeKind, Tier};

use crate::grant::{Permission, Table, KERNEL_PACKAGE};

const KERNEL_VERSION: &str = "0.1.0";

pub const FRAME: &str = "ui:frame";
pub const SECRETS: &str = "secrets";
pub const NETWORK: &str = "network:connect";
pub const SPAWN: &str = "process:spawn";
pub const IPC: &str = "ipc:connect";

pub fn table() -> Table {
    Table::new(
        vec![
            ("hestia:kernel/types", None),
            ("hestia:kernel/log", None),
            ("hestia:kernel/app", None),
            ("hestia:kernel/data", None),
            ("hestia:kernel/settings", None),
            ("hestia:kernel/permissions", None),
            ("hestia:kernel/secrets", Some(SECRETS)),
            ("hestia:kernel/messages", None),
            ("hestia:kernel/progress", None),
            ("hestia:kernel/notify", None),
            ("hestia:kernel/badge", None),
            ("hestia:kernel/download", Some(NETWORK)),
            ("hestia:kernel/programs", Some(SPAWN)),
            ("hestia:kernel/ipc", Some(IPC)),
            ("wasi:http/types", Some(NETWORK)),
            ("wasi:http/outgoing-handler", Some(NETWORK)),
            ("hestia:kernel/lifecycle", None),
            ("hestia:kernel/settings-changed", None),
            ("hestia:kernel/jobs", None),
            ("hestia:kernel/commands", None),
            ("hestia:kernel/on-schedule", None),
            ("hestia:kernel/on-job-done", None),
            ("hestia:kernel/ui-requests", None),
        ],
        vec![
            Permission {
                name: SECRETS,
                tier: Tier::Sandboxed,
                scope: None,
                prompt: "Keep secrets you enter for it, such as tokens",
            },
            Permission {
                name: NETWORK,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Hosts),
                prompt: "Connect to the listed hosts over https and download files from them",
            },
            Permission {
                name: SPAWN,
                tier: Tier::Unrestricted,
                scope: Some(ScopeKind::Programs),
                prompt: "Run the listed programs on your computer, with the listed arguments",
            },
            Permission {
                name: IPC,
                tier: Tier::Unrestricted,
                scope: Some(ScopeKind::Endpoints),
                prompt: "Talk to the listed local sockets and pipes, which other programs serve",
            },
            Permission {
                name: FRAME,
                tier: Tier::Sandboxed,
                scope: None,
                prompt: "Show pages of its own in a frame under its name, which draw anything inside it; a page that stops responding is closed and paused",
            },
        ],
    )
    .versioned(KERNEL_PACKAGE, KERNEL_VERSION)
    .providers(&[
        "hestia:kernel/lifecycle",
        "hestia:kernel/settings-changed",
        "hestia:kernel/commands",
        "hestia:kernel/on-schedule",
        "hestia:kernel/on-job-done",
        "hestia:kernel/ui-requests",
    ])
    .wasm_only(&[
        "hestia:kernel/log",
        "hestia:kernel/progress",
        "hestia:kernel/badge",
        "hestia:kernel/secrets",
        "hestia:kernel/programs",
        "hestia:kernel/ipc",
        "hestia:kernel/download",
        "hestia:kernel/data",
        "hestia:kernel/jobs",
        "wasi:http/types",
    ])
}
