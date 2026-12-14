use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::core::host::{Arch, Os};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RuleAction {
    Allow,
    Disallow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Rule {
    pub action: RuleAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<OsRule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<BTreeMap<String, bool>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct OsRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Environment {
    pub os: Os,
    pub arch: Arch,
    pub features: Features,
}

#[derive(Debug, Clone, Copy, Default)]
#[expect(clippy::struct_excessive_bools)]
pub(crate) struct Features {
    pub is_demo_user: bool,
    pub has_custom_resolution: bool,
    pub has_quick_plays_support: bool,
    pub is_quick_play_singleplayer: bool,
    pub is_quick_play_multiplayer: bool,
    pub is_quick_play_realms: bool,
}

impl Features {
    pub(crate) fn get(&self, name: &str) -> bool {
        match name {
            "is_demo_user" => self.is_demo_user,
            "has_custom_resolution" => self.has_custom_resolution,
            "has_quick_plays_support" => self.has_quick_plays_support,
            "is_quick_play_singleplayer" => self.is_quick_play_singleplayer,
            "is_quick_play_multiplayer" => self.is_quick_play_multiplayer,
            "is_quick_play_realms" => self.is_quick_play_realms,
            _ => false,
        }
    }
}

pub(crate) fn allows(rules: Option<&[Rule]>, environment: &Environment) -> bool {
    let Some(rules) = rules else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }
    rules
        .iter()
        .rev()
        .find(|rule| matches(rule, environment))
        .is_some_and(|rule| rule.action == RuleAction::Allow)
}

fn matches(rule: &Rule, environment: &Environment) -> bool {
    let os = rule
        .os
        .as_ref()
        .is_none_or(|os| os_matches(os, environment));
    let features = rule.features.as_ref().is_none_or(|features| {
        features
            .iter()
            .all(|(name, expected)| environment.features.get(name) == *expected)
    });
    os && features
}

fn os_matches(rule: &OsRule, environment: &Environment) -> bool {
    rule.name
        .as_deref()
        .is_none_or(|name| name == os_name(environment.os))
        && rule
            .arch
            .as_deref()
            .is_none_or(|arch| arch_matches(arch, environment.arch))
        && rule
            .version
            .as_deref()
            .is_none_or(|version| version_matches(version, environment.os))
}

const WINDOWS_10: &str = "^10\\.";

pub(crate) fn os_name(os: Os) -> &'static str {
    match os {
        Os::Linux => "linux",
        Os::Windows => "windows",
        Os::MacOs => "osx",
    }
}

pub(crate) fn arch_bits(arch: Arch) -> &'static str {
    match arch {
        Arch::X86 => "32",
        Arch::X64 | Arch::Arm64 => "64",
    }
}

fn arch_matches(name: &str, arch: Arch) -> bool {
    match name {
        "x86" | "i386" | "i686" => arch == Arch::X86,
        "x64" | "x86_64" | "amd64" => arch == Arch::X64,
        "arm64" | "aarch64" => arch == Arch::Arm64,
        _ => false,
    }
}

fn version_matches(pattern: &str, os: Os) -> bool {
    os == Os::Windows && pattern == WINDOWS_10
}
