use proto::plugin::{ScopeKind, Tier};

use crate::grant::{Permission, Table};

pub const PACKAGE: &str = "hestia:instances";
const VERSION: &str = "0.1.0";

pub(super) const READ: &str = "instances:read";
pub(super) const MANAGE: &str = "instances:manage";
pub(super) const LAUNCH: &str = "instances:launch";
pub(super) const PATCH: &str = "instances:patch";

/// `hestia:instances`. Managing is unrestricted; a wrapper program also needs
/// `process:spawn`.
pub fn table() -> Table {
    Table::new(
        vec![
            ("hestia:instances/types", None),
            ("hestia:instances/instance-read", Some(READ)),
            ("hestia:instances/instance-manage", Some(MANAGE)),
            ("hestia:instances/instance-launch", Some(LAUNCH)),
            ("hestia:instances/before-launch", Some(PATCH)),
            ("hestia:instances/on-instance-launched", Some(READ)),
            ("hestia:instances/on-instance-exited", Some(READ)),
            ("hestia:instances/on-instance-changed", Some(READ)),
        ],
        vec![
            Permission {
                name: READ,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "See the instances you choose, their worlds and what happens to them",
            },
            Permission {
                name: MANAGE,
                tier: Tier::Unrestricted,
                scope: Some(ScopeKind::Entries),
                prompt: "Create, change, move between game versions and remove the instances you choose",
            },
            Permission {
                name: LAUNCH,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "Launch and stop the instances you choose",
            },
            Permission {
                name: PATCH,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Jvm),
                prompt: "Adjust the JVM settings listed for each launch of the instances you choose, run the game through a program marked as a wrapper (which sees your session, including the account token), or stop a launch",
            },
        ],
    )
    .versioned(PACKAGE, VERSION)
    .entries_too(&[PATCH])
    .hooks(&["hestia:instances/before-launch"])
    .topics(&[
        "hestia:instances/on-instance-launched",
        "hestia:instances/on-instance-exited",
        "hestia:instances/on-instance-changed",
    ])
}
