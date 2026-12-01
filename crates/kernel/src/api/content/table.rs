use proto::plugin::{ScopeKind, Tier};

use crate::grant::{Permission, Table};

pub const PACKAGE: &str = "hestia:content";
const VERSION: &str = "0.1.0";

pub(super) const READ: &str = "content:read";
pub(super) const INSTALL: &str = "content:install";
pub(crate) const CONTENT_PROVIDE: &str = "content:provide";
pub(crate) const PACK_PROVIDE: &str = "pack:provide";
pub(super) const GUARD: &str = "content:guard";

/// `hestia:content`. Installing and removing add and delete code the game runs, and a provider
/// picks the files it runs, so those three are unrestricted. The guard hook has a permission of
/// its own, so holding `content:read` never lets a plugin hook an install.
pub fn table() -> Table {
    Table::new(
        vec![
            ("hestia:content/types", None),
            ("hestia:content/content-read", Some(READ)),
            ("hestia:content/content-install", Some(INSTALL)),
            ("hestia:content/content-provider", Some(CONTENT_PROVIDE)),
            ("hestia:content/pack-provider", Some(PACK_PROVIDE)),
            ("hestia:content/before-content-install", Some(GUARD)),
            ("hestia:content/on-content-changed", Some(READ)),
        ],
        vec![
            Permission {
                name: READ,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "Search content sources and see what the servers and instances you choose have installed",
            },
            Permission {
                name: INSTALL,
                tier: Tier::Unrestricted,
                scope: Some(ScopeKind::Entries),
                prompt: "Install, remove, update and hold content of the servers and instances you choose, which runs inside the game",
            },
            Permission {
                name: CONTENT_PROVIDE,
                tier: Tier::Unrestricted,
                scope: None,
                prompt: "Offer a content source, choosing the files the game runs",
            },
            Permission {
                name: PACK_PROVIDE,
                tier: Tier::Unrestricted,
                scope: None,
                prompt: "Offer a modpack format, choosing the files an imported pack installs, the memory and JVM settings it asks for, and what an export carries",
            },
            Permission {
                name: GUARD,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "Warn or stop content being installed into the servers and instances you choose",
            },
        ],
    )
    .versioned(PACKAGE, VERSION)
    .providers(&[
        "hestia:content/content-provider",
        "hestia:content/pack-provider",
    ])
    .hooks(&["hestia:content/before-content-install"])
    .topics(&["hestia:content/on-content-changed"])
}
