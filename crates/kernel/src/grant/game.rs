use proto::plugin::{ScopeKind, Tier};

use super::{Permission, Table};

/// The WIT package of the platform: the host provides it, so it has no built-in.
pub const PACKAGE: &str = "hestia:game";

pub const GAME_READ: &str = "game:read";
pub const JAVA_READ: &str = "java:read";
pub const JAVA_INSTALL: &str = "java:install";
pub const JAVA_UNINSTALL: &str = "java:uninstall";
pub const ACCOUNT_READ: &str = "account:read";
pub const PROCESS_READ: &str = "process:read";
pub const FLAVOR_PROVIDE: &str = "flavor:provide";
pub const JAVA_PROVIDE: &str = "java:provide";

pub const VERSION: &str = "0.1.0";

/// `hestia:game`: what the launcher offers every feature. Uninstalling a
/// runtime deletes from the user's `java/` and can break an entry pinned to it,
/// and a provider chooses the code or the runtime Hestia executes, so those
/// three are unrestricted.
pub(super) fn table() -> Table {
    Table::new(
        vec![
            ("hestia:game/types", None),
            ("hestia:game/flavors", Some(GAME_READ)),
            ("hestia:game/java-read", Some(JAVA_READ)),
            ("hestia:game/java-install", Some(JAVA_INSTALL)),
            ("hestia:game/java-uninstall", Some(JAVA_UNINSTALL)),
            ("hestia:game/accounts", Some(ACCOUNT_READ)),
            ("hestia:game/processes", Some(PROCESS_READ)),
            ("hestia:game/flavor-provider", Some(FLAVOR_PROVIDE)),
            ("hestia:game/java-provider", Some(JAVA_PROVIDE)),
        ],
        vec![
            Permission {
                name: GAME_READ,
                tier: Tier::Sandboxed,
                scope: None,
                prompt: "Read the game flavors and versions Hestia offers",
            },
            Permission {
                name: JAVA_READ,
                tier: Tier::Sandboxed,
                scope: None,
                prompt: "See the Java runtimes installed and available",
            },
            Permission {
                name: JAVA_INSTALL,
                tier: Tier::Sandboxed,
                scope: None,
                prompt: "Install a Java runtime from a vetted release",
            },
            Permission {
                name: JAVA_UNINSTALL,
                tier: Tier::Unrestricted,
                scope: None,
                prompt: "Uninstall a Java runtime, so an entry pinned to it no longer starts",
            },
            Permission {
                name: ACCOUNT_READ,
                tier: Tier::Sandboxed,
                scope: None,
                prompt: "See the names and ids of the signed-in accounts, never their tokens",
            },
            Permission {
                name: PROCESS_READ,
                tier: Tier::Sandboxed,
                scope: Some(ScopeKind::Entries),
                prompt: "See what is running for the servers and instances you choose",
            },
            Permission {
                name: FLAVOR_PROVIDE,
                tier: Tier::Unrestricted,
                scope: None,
                prompt: "Offer game flavors, choosing the code a server or instance runs",
            },
            Permission {
                name: JAVA_PROVIDE,
                tier: Tier::Unrestricted,
                scope: None,
                prompt: "Offer a Java distribution, choosing the runtime Hestia executes",
            },
        ],
    )
    .versioned(PACKAGE, VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grant::Gate;

    #[test]
    fn the_kernel_table_carries_the_platform_package_for_author_tooling() {
        let table = crate::grant::kernel_table();
        assert_eq!(table.version(PACKAGE), Some(VERSION));
        assert!(matches!(
            table.gate("hestia:game/flavor-provider"),
            Gate::Needs(permission) if permission.tier == Tier::Unrestricted
        ));
    }
}
