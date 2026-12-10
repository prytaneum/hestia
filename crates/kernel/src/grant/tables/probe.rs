use proto::plugin::{ScopeKind, Tier};

use crate::grant::{Permission, Stability, Table};

pub const PACKAGE: &str = "hestia:probe";
pub const READ: &str = "probe:read";
pub const ENTRIES: &str = "probe:entries";

pub fn table() -> Table {
    Table::new(
        vec![
            ("hestia:probe/read", Some(READ)),
            ("hestia:probe/work", None),
            ("hestia:probe/entries", Some(ENTRIES)),
            ("hestia:probe/filler", None),
            ("hestia:probe/on-entry-opened", Some(ENTRIES)),
            ("hestia:probe/on-echoed", Some(READ)),
            ("hestia:probe/before-echo", None),
            ("hestia:probe/preview", None),
            ("hestia:probe/legacy", None),
        ],
        vec![
            Permission {
                name: READ,
                tier: Tier::Sandboxed,
                scope: None,
                prompt: "Read what the probe built-in echoes",
            },
            Permission {
                name: ENTRIES,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "Open and create entries of the probe built-in",
            },
        ],
    )
    .versioned(PACKAGE, "0.1.0")
    .providers(&["hestia:probe/filler"])
    .hooks(&["hestia:probe/before-echo"])
    .topics(&["hestia:probe/on-entry-opened", "hestia:probe/on-echoed"])
    .stability(
        "hestia:probe/preview",
        Stability::Unstable { feature: "preview" },
    )
    .stability(
        "hestia:probe/legacy",
        Stability::Stable {
            since: "0.1.0",
            deprecated: Some("0.1.0"),
        },
    )
}
