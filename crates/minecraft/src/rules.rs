//! Mojang's `rules` vocabulary: which of a manifest's libraries and arguments
//! apply to a machine.

use proto::rules::{Rule, RuleAction};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Target {
    os: String,
    arch: String,
}

/// Host OS in Mojang's rule vocabulary (`os.name`).
pub(crate) fn host_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

/// Host architecture in the vocabulary of a rule's `os.arch`.
fn host_arch() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        std::env::consts::ARCH
    }
}

fn host_target() -> Target {
    Target {
        os: host_os().to_string(),
        arch: host_arch().to_string(),
    }
}

/// Whether `rules` allow something on `target`. No rules allows it. Otherwise
/// the last rule that applies decides, and nothing allows it until one does. A
/// rule applies when its `os` matches (a missing `name` or `arch` matches any);
/// one that names `features` is skipped, since no feature is enabled.
fn allow(rules: &[Rule], target: &Target) -> bool {
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for rule in rules {
        if rule.features.is_some() {
            continue;
        }
        let matches = rule.os.as_ref().is_none_or(|os| {
            os.name.as_deref().is_none_or(|name| name == target.os)
                && os.arch.as_deref().is_none_or(|arch| arch == target.arch)
        });
        if matches {
            allowed = rule.action == RuleAction::Allow;
        }
    }
    allowed
}

/// [`allow`] for the `rules` array of a Mojang manifest on this machine. A
/// value that is not a list of rules does not gate anything.
pub(crate) fn allow_manifest(rules: &Value) -> bool {
    match serde_json::from_value::<Vec<Rule>>(rules.clone()) {
        Ok(rules) => allow(&rules, &host_target()),
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use proto::rules::OsRule;
    use serde_json::json;

    use super::*;

    fn on(os: &str, arch: &str) -> Target {
        Target {
            os: os.into(),
            arch: arch.into(),
        }
    }

    fn rule(action: RuleAction, os: Option<&str>, arch: Option<&str>) -> Rule {
        Rule {
            action,
            os: (os.is_some() || arch.is_some()).then(|| OsRule {
                name: os.map(str::to_string),
                arch: arch.map(str::to_string),
                version: None,
            }),
            features: None,
        }
    }

    #[test]
    fn the_last_applicable_rule_decides_and_nothing_allows_until_one_does() {
        use RuleAction::{Allow, Disallow};
        let osx = vec![rule(Allow, Some("osx"), None)];
        let all_but_osx = vec![rule(Allow, None, None), rule(Disallow, Some("osx"), None)];
        let arm_linux = vec![rule(Allow, Some("linux"), Some("arm64"))];
        let later_wins = vec![
            rule(Disallow, Some("linux"), None),
            rule(Allow, Some("linux"), None),
        ];
        for (rules, os, arch, allowed) in [
            (&osx, "osx", "arm64", true),
            (&osx, "linux", "x86_64", false),
            (&all_but_osx, "windows", "x86_64", true),
            (&all_but_osx, "osx", "arm64", false),
            (&arm_linux, "linux", "arm64", true),
            (&arm_linux, "linux", "x86_64", false),
            (&arm_linux, "windows", "arm64", false),
            (&later_wins, "linux", "x86_64", true),
        ] {
            assert_eq!(
                allow(rules, &on(os, arch)),
                allowed,
                "{os} {arch} {rules:?}"
            );
        }
    }

    #[test]
    fn a_rule_naming_features_is_skipped() {
        let featured = Rule {
            action: RuleAction::Allow,
            os: None,
            features: Some([("is_demo_user".to_string(), true)].into()),
        };
        assert!(!allow(
            std::slice::from_ref(&featured),
            &on("linux", "x86_64")
        ));
        let rules = [rule(RuleAction::Allow, Some("linux"), None), featured];
        assert!(allow(&rules, &on("linux", "x86_64")));
    }

    #[test]
    fn a_mojang_manifest_array_gates_by_the_host() {
        let host = host_os();
        let other = if host == "linux" { "windows" } else { "linux" };
        let only_here = json!([{ "action": "allow", "os": { "name": host } }]);
        let only_there = json!([{ "action": "allow", "os": { "name": other } }]);
        assert!(allow_manifest(&only_here));
        assert!(!allow_manifest(&only_there));
        assert!(allow_manifest(&json!([])));
        assert!(allow_manifest(&json!("nonsense")));
    }
}
