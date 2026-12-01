use proto::plugin::{ScopeKind, Tier};

use crate::grant::{Permission, Table};

pub const PACKAGE: &str = "hestia:servers";
const VERSION: &str = "0.1.0";

pub(super) const READ: &str = "servers:read";
pub(super) const MANAGE: &str = "servers:manage";
pub(super) const CONTROL: &str = "servers:control";
pub(super) const CONSOLE: &str = "servers:console";
pub(super) const FILES_READ: &str = "servers:files-read";
pub(super) const FILES: &str = "servers:files";
pub(super) const BACKUP: &str = "servers:backup";
pub(super) const RESTORE: &str = "servers:restore";
pub(super) const TASKS: &str = "servers:tasks";
pub(super) const PATCH: &str = "servers:patch";

/// `hestia:servers`. Managing servers (which deletes them), a console command, a
/// file write and a restore reach native code or delete the user's data, so
/// those four are unrestricted. Reading files is its own permission, so a plugin
/// that only reads a mod's config never holds the right to write.
pub fn table() -> Table {
    Table::new(
        vec![
            ("hestia:servers/types", None),
            ("hestia:servers/server-read", Some(READ)),
            ("hestia:servers/server-manage", Some(MANAGE)),
            ("hestia:servers/server-control", Some(CONTROL)),
            ("hestia:servers/server-console", Some(CONSOLE)),
            ("hestia:servers/server-files-read", Some(FILES_READ)),
            ("hestia:servers/server-files", Some(FILES)),
            ("hestia:servers/server-backup", Some(BACKUP)),
            ("hestia:servers/server-restore", Some(RESTORE)),
            ("hestia:servers/server-tasks", Some(TASKS)),
            ("hestia:servers/before-server-start", Some(PATCH)),
            ("hestia:servers/on-server-started", Some(READ)),
            ("hestia:servers/on-server-ready", Some(READ)),
            ("hestia:servers/on-server-stopped", Some(READ)),
            ("hestia:servers/on-server-changed", Some(READ)),
        ],
        vec![
            Permission {
                name: READ,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "See your servers, their status, worlds, backups and tasks, and hear when they start and stop",
            },
            Permission {
                name: MANAGE,
                tier: Tier::Unrestricted,
                scope: Some(ScopeKind::Entries),
                prompt: "Create, rename, reconfigure, change the version of and delete servers",
            },
            Permission {
                name: CONTROL,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "Start, stop and restart servers",
            },
            Permission {
                name: CONSOLE,
                tier: Tier::Unrestricted,
                scope: Some(ScopeKind::Entries),
                prompt: "Run console commands on servers, which can do anything an operator can",
            },
            Permission {
                name: FILES_READ,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Paths),
                prompt: "List and read the listed paths of servers, never server.properties",
            },
            Permission {
                name: FILES,
                tier: Tier::Unrestricted,
                scope: Some(ScopeKind::Paths),
                prompt: "Write, move, copy, delete and unpack files under the listed paths of servers",
            },
            Permission {
                name: BACKUP,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "Back up servers",
            },
            Permission {
                name: RESTORE,
                tier: Tier::Unrestricted,
                scope: Some(ScopeKind::Entries),
                prompt: "Restore a backup over a server's world, or delete one",
            },
            Permission {
                name: TASKS,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "Schedule tasks on servers, each also needing the permission its action uses",
            },
            Permission {
                name: PATCH,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Jvm),
                prompt: "Adjust the listed JVM settings when a Java server you choose starts, or stop it from starting",
            },
        ],
    )
    .versioned(PACKAGE, VERSION)
    .entries_too(&[FILES_READ, FILES, PATCH])
    .hooks(&["hestia:servers/before-server-start"])
    .topics(&[
        "hestia:servers/on-server-started",
        "hestia:servers/on-server-ready",
        "hestia:servers/on-server-stopped",
        "hestia:servers/on-server-changed",
    ])
}
