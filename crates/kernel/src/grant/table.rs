use proto::plugin::{ScopeKind, Tier};

#[derive(Debug, Clone, Copy)]
pub struct Permission {
    pub name: &'static str,
    pub tier: Tier,
    /// [`ScopeKind::Entries`] is chosen by the user instead of the manifest.
    pub scope: Option<ScopeKind>,
    pub prompt: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stability {
    #[default]
    Baseline,
    Stable {
        since: &'static str,
        deprecated: Option<&'static str>,
    },
    /// May change in any release.
    Unstable { feature: &'static str },
}

pub enum Gate<'a> {
    Open,
    Needs(&'a Permission),
    Unknown,
}

/// What a plugin exports for the host to call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Export {
    /// Runs inside the host's start path and answers with a verdict.
    Hook,
    /// Answers the host's call or does work the host asks for.
    Provider,
    /// Hears an event the registry publishes; its name starts `on-`.
    Topic,
}

/// A function with no interface here is unreachable, so there is no denied list.
#[derive(Debug, Clone, Default)]
pub struct Table {
    interfaces: Vec<(&'static str, Option<&'static str>)>,
    permissions: Vec<Permission>,
    versions: Vec<(&'static str, &'static str)>,
    stability: Vec<(&'static str, Stability)>,
    entry_scoped: Vec<&'static str>,
    exports: Vec<(&'static str, Export)>,
    wasm_only: Vec<&'static str>,
}

impl Table {
    /// `interfaces` are `package/interface` names without a version.
    pub fn new(
        interfaces: Vec<(&'static str, Option<&'static str>)>,
        permissions: Vec<Permission>,
    ) -> Self {
        Table {
            interfaces,
            permissions,
            ..Table::default()
        }
    }

    /// A plugin built against a later version is refused.
    pub fn versioned(mut self, package: &'static str, version: &'static str) -> Self {
        self.versions.push((package, version));
        self
    }

    /// The user also picks the entries each named permission reaches, beside the manifest scope
    /// its own `scope` names.
    pub fn entries_too(mut self, permissions: &[&'static str]) -> Self {
        self.entry_scoped.extend_from_slice(permissions);
        self
    }

    /// Whether the user picks the entries `permission` reaches.
    pub fn takes_entries(&self, permission: &Permission) -> bool {
        permission.scope == Some(ScopeKind::Entries) || self.entry_scoped.contains(&permission.name)
    }

    pub fn stability(mut self, interface: &'static str, stability: Stability) -> Self {
        self.stability.push((interface, stability));
        self
    }

    pub fn hooks(self, interfaces: &[&'static str]) -> Self {
        self.exporting(Export::Hook, interfaces)
    }

    pub fn providers(self, interfaces: &[&'static str]) -> Self {
        self.exporting(Export::Provider, interfaces)
    }

    pub fn topics(self, interfaces: &[&'static str]) -> Self {
        self.exporting(Export::Topic, interfaces)
    }

    fn exporting(mut self, kind: Export, interfaces: &[&'static str]) -> Self {
        self.exports
            .extend(interfaces.iter().map(|name| (*name, kind)));
        self
    }

    /// Imports that only WASM code may use: a UI module reaches them through `request` and `run`.
    pub fn wasm_only(mut self, interfaces: &[&'static str]) -> Self {
        self.wasm_only.extend_from_slice(interfaces);
        self
    }

    pub fn export_of(&self, interface: &str) -> Option<Export> {
        self.exports
            .iter()
            .find(|(name, _)| *name == interface)
            .map(|(_, kind)| *kind)
    }

    pub fn is_wasm_only(&self, interface: &str) -> bool {
        self.wasm_only.contains(&interface)
    }

    pub fn wasm_only_interfaces(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.wasm_only.iter().copied()
    }

    pub fn exports(&self) -> impl Iterator<Item = (&'static str, Export)> + '_ {
        self.exports.iter().copied()
    }

    pub fn version(&self, package: &str) -> Option<&'static str> {
        self.versions
            .iter()
            .find(|(name, _)| *name == package)
            .map(|(_, version)| *version)
    }

    pub fn stability_of(&self, interface: &str) -> Stability {
        self.stability
            .iter()
            .find(|(name, _)| *name == interface)
            .map_or(Stability::Baseline, |(_, stability)| *stability)
    }

    pub fn interfaces(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.interfaces.iter().map(|(name, _)| *name)
    }

    pub fn stabilities(&self) -> impl Iterator<Item = (&'static str, Stability)> + '_ {
        self.stability.iter().copied()
    }

    /// Adds `package`'s table, refusing an interface or permission that is not its own.
    pub fn merge(&mut self, package: &str, other: Table) -> Result<(), String> {
        let prefix = format!("{package}/");
        for (interface, permission) in &other.interfaces {
            if !interface.starts_with(&prefix) {
                return Err(format!("'{interface}' is not an interface of {package}"));
            }
            if self.interfaces.iter().any(|(held, _)| held == interface) {
                return Err(format!("'{interface}' is in two tables"));
            }
            if let Some(name) = permission {
                if !other.permissions.iter().any(|p| p.name == *name) {
                    return Err(format!(
                        "'{interface}' needs '{name}', which {package} lacks"
                    ));
                }
            }
        }
        if let Some(taken) = other
            .permissions
            .iter()
            .find(|p| self.permissions.iter().any(|held| held.name == p.name))
        {
            return Err(format!("permission '{}' is in two tables", taken.name));
        }
        if other.version(package).is_none() {
            return Err(format!("{package} states no version"));
        }
        if let Some((name, _)) = other.versions.iter().find(|(name, _)| *name != package) {
            return Err(format!("'{name}' is not {package}"));
        }
        let unparsable = other
            .versions
            .iter()
            .map(|(_, version)| version)
            .chain(
                other
                    .stability
                    .iter()
                    .flat_map(|(_, stability)| match stability {
                        Stability::Stable { since, deprecated } => {
                            vec![since, deprecated.as_ref().unwrap_or(since)]
                        }
                        _ => Vec::new(),
                    }),
            )
            .find(|version| semver::Version::parse(version).is_err());
        if let Some(version) = unparsable {
            return Err(format!("'{version}' is not a version"));
        }
        if let Some((name, _)) = other
            .stability
            .iter()
            .find(|(name, _)| !other.interfaces.iter().any(|(held, _)| held == name))
        {
            return Err(format!("'{name}' is not an interface of {package}"));
        }
        if let Some(name) = other
            .entry_scoped
            .iter()
            .find(|name| !other.permissions.iter().any(|p| p.name == **name))
        {
            return Err(format!("'{name}' is not a permission of {package}"));
        }
        let named = |name: &str| other.interfaces.iter().any(|(held, _)| *held == name);
        if let Some((name, _)) = other.exports.iter().find(|(name, _)| !named(name)) {
            return Err(format!("'{name}' is not an interface of {package}"));
        }
        if let Some((name, _)) = other.exports.iter().find(|(name, kind)| {
            *kind == Export::Topic
                && !name
                    .rsplit('/')
                    .next()
                    .is_some_and(|n| n.starts_with("on-"))
        }) {
            return Err(format!("topic '{name}' is not named on-*"));
        }
        if let Some(name) = other
            .wasm_only
            .iter()
            .find(|name| !named(name) || other.export_of(name).is_some())
        {
            return Err(format!("'{name}' cannot be WASM-only in {package}"));
        }
        self.interfaces.extend(other.interfaces);
        self.exports.extend(other.exports);
        self.wasm_only.extend(other.wasm_only);
        self.permissions.extend(other.permissions);
        self.versions.extend(other.versions);
        self.stability.extend(other.stability);
        self.entry_scoped.extend(other.entry_scoped);
        Ok(())
    }

    pub fn knows_package(&self, package: &str) -> bool {
        self.interfaces
            .iter()
            .any(|(interface, _)| interface.split_once('/').is_some_and(|(p, _)| p == package))
    }

    pub fn permission(&self, name: &str) -> Option<&Permission> {
        self.permissions
            .iter()
            .find(|permission| permission.name == name)
    }

    pub fn gate(&self, interface: &str) -> Gate<'_> {
        let Some((_, permission)) = self.interfaces.iter().find(|(name, _)| *name == interface)
        else {
            return Gate::Unknown;
        };
        let Some(name) = permission else {
            return Gate::Open;
        };
        match self.permissions.iter().find(|p| p.name == *name) {
            Some(permission) => Gate::Needs(permission),
            None => Gate::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn permission(name: &'static str) -> Permission {
        Permission {
            name,
            tier: Tier::Sandboxed,
            scope: None,
            prompt: "p",
        }
    }

    #[test]
    fn a_package_table_speaks_only_for_its_own_package() {
        let refused = [
            ("hestia:kernel/log", None, None, "the kernel's interface"),
            ("hestia:other/x", None, None, "another package's"),
            (
                "hestia:probe/x",
                Some("probe:x"),
                None,
                "a permission it lacks",
            ),
            (
                "hestia:probe/x",
                Some("secrets"),
                Some(permission("secrets")),
                "a kernel permission",
            ),
        ];
        for (interface, needs, extra, case) in refused {
            let mut table = crate::grant::kernel_table();
            let other = Table::new(vec![(interface, needs)], extra.into_iter().collect())
                .versioned("hestia:probe", "0.1.0");
            assert!(table.merge("hestia:probe", other).is_err(), "{case}");
        }
        let read = || Table::new(vec![("hestia:probe/read", None)], vec![]);
        for (other, case) in [
            (read(), "no version"),
            (read().versioned("hestia:probe", "latest"), "not a version"),
            (
                read().versioned("hestia:probe", "0.1.0").stability(
                    "hestia:probe/read",
                    Stability::Stable {
                        since: "soon",
                        deprecated: None,
                    },
                ),
                "a since that is not a version",
            ),
        ] {
            assert!(
                crate::grant::kernel_table()
                    .merge("hestia:probe", other)
                    .is_err(),
                "{case}"
            );
        }
        let read = || read().versioned("hestia:probe", "0.1.0");
        for (other, case) in [
            (
                read().topics(&["hestia:probe/read"]),
                "a topic not named on-*",
            ),
            (
                read().providers(&["hestia:probe/ghost"]),
                "an export it lacks",
            ),
            (
                read().wasm_only(&["hestia:probe/ghost"]),
                "WASM-only it lacks",
            ),
            (
                read()
                    .providers(&["hestia:probe/read"])
                    .wasm_only(&["hestia:probe/read"]),
                "an export that is WASM-only",
            ),
        ] {
            assert!(
                crate::grant::kernel_table()
                    .merge("hestia:probe", other)
                    .is_err(),
                "{case}"
            );
        }
        let mut table = crate::grant::kernel_table();
        let probe = || {
            Table::new(
                vec![("hestia:probe/read", Some("probe:read"))],
                vec![permission("probe:read")],
            )
            .versioned("hestia:probe", "0.1.0")
        };
        table.merge("hestia:probe", probe()).unwrap();
        assert!(matches!(table.gate("hestia:probe/read"), Gate::Needs(_)));
        assert!(
            table.merge("hestia:probe", probe()).is_err(),
            "an interface in two tables"
        );
    }
}
