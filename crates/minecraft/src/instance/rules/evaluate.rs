use super::Environment;
use super::os::{arch_matches, os_name, version_matches};
use crate::instance::meta::{OsRule, Rule, RuleAction};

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
