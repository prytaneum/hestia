#[cfg(feature = "sandbox")]
use proto::plugin::Choice;
use proto::plugin::{Grant, GrantAdditions, GrantedPermission, PermissionScope, Program};
#[cfg(feature = "sandbox")]
use sha2::{Digest, Sha256};

#[cfg(feature = "sandbox")]
use super::GrantError;
#[cfg(feature = "sandbox")]
use crate::bundle::Bundle;
use crate::commands;

#[cfg(feature = "sandbox")]
/// Covers the id, the exact manifest and component bytes (`-` for no component), the bundle
/// digest, every permission with its scope, requirements, optionality and, for a repository's
/// package, the repository and author key. Hestia's own properties (prompt text, tiers, which
/// permissions take the entries scope) are left out, so changing them never invalidates an
/// approval: a permission that gains the entries scope reaches none until the user picks.
pub fn approval_digest(
    id: &str,
    manifest: &[u8],
    wasm: Option<&[u8]>,
    bundle: &Bundle,
    grant: &Grant,
    signer: Option<(&str, &str)>,
) -> String {
    let mut hash = Sha256::new();
    let mut field = |bytes: &[u8]| {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    };
    field(b"hestia-approval-v1");
    field(id.as_bytes());
    field(&Sha256::digest(manifest));
    match wasm {
        Some(wasm) => field(&Sha256::digest(wasm)),
        None => field(b"-"),
    }
    field(bundle.digest().as_bytes());
    let mut permissions: Vec<_> = grant.permissions.iter().collect();
    permissions.sort_by(|a, b| a.permission.cmp(&b.permission));
    field(&(permissions.len() as u64).to_le_bytes());
    for permission in permissions {
        field(permission.permission.as_bytes());
        field(&[permission.optional as u8]);
        let scope = permission.scope.clone().unwrap_or_default();
        field(
            match permission.scope {
                Some(_) => scope.kind.to_string(),
                None => String::new(),
            }
            .as_bytes(),
        );
        for mut list in [scope.values, scope.unhashed] {
            list.sort_unstable();
            field(&(list.len() as u64).to_le_bytes());
            for value in list {
                field(value.as_bytes());
            }
        }
        let mut programs = scope.programs;
        programs.sort_unstable_by(|a, b| (&a.path, &a.args).cmp(&(&b.path, &b.args)));
        field(&(programs.len() as u64).to_le_bytes());
        for program in programs {
            field(program.path.as_bytes());
            field(&(program.args.len() as u64).to_le_bytes());
            for arg in &program.args {
                field(arg.as_bytes());
            }
            field(program.sha256.as_bytes());
            field(&[program.wrapper as u8]);
        }
    }
    let mut requires: Vec<&str> = grant.requires.iter().map(String::as_str).collect();
    requires.sort_unstable();
    field(&(requires.len() as u64).to_le_bytes());
    for package in requires {
        field(package.as_bytes());
    }
    let mut schedules: Vec<_> = grant.schedules.iter().collect();
    schedules.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    field(&(schedules.len() as u64).to_le_bytes());
    for schedule in schedules {
        field(schedule.id.as_bytes());
        field(schedule.every.as_bytes());
    }
    let (repository, author) = signer.unwrap_or_default();
    field(repository.as_bytes());
    field(author.as_bytes());
    hex::encode(hash.finalize())
}

/// Dropping or narrowing never widens, and a new optional permission arrives declined, so it
/// does not widen either.
pub fn widens(old: &Grant, new: &Grant) -> bool {
    additions(old, new).widens()
}

/// What `new` asks beyond `old`; `widens` is whether any of it needs approval again.
pub fn additions(old: &Grant, new: &Grant) -> GrantAdditions {
    let mut added = GrantAdditions {
        requires: new
            .requires
            .iter()
            .filter(|package| !old.requires.contains(package))
            .cloned()
            .collect(),
        dependencies: new
            .dependencies
            .iter()
            .filter(|dependency| !old.dependencies.contains(dependency))
            .cloned()
            .collect(),
        contributes: new
            .contributes
            .iter()
            .filter(|export| !old.contributes.contains(export))
            .cloned()
            .collect(),
        schedules: new
            .schedules
            .iter()
            .filter(|schedule| {
                let every = commands::interval(&schedule.every);
                !old.schedules.iter().any(|before| {
                    before.id == schedule.id && commands::interval(&before.every) <= every
                })
            })
            .cloned()
            .collect(),
        ..GrantAdditions::default()
    };
    for granted in &new.permissions {
        let before = old
            .permissions
            .iter()
            .find(|before| before.permission == granted.permission);
        match before {
            None if granted.optional => added.new_optional.push(granted.clone()),
            None => added.permissions.push(granted.clone()),
            Some(before) => {
                let wider = scope_widens(before, granted);
                let now_required = before.optional && !granted.optional;
                if wider || now_required {
                    let mut gained = granted.clone();
                    if wider && !now_required {
                        gained.scope = gained.scope.map(|now| gained_scope(before, now));
                    }
                    added.permissions.push(gained);
                }
            }
        }
    }
    added
}

fn gained_scope(before: &GrantedPermission, now: PermissionScope) -> PermissionScope {
    let Some(held) = &before.scope else {
        return now;
    };
    if now.kind != held.kind {
        return now;
    }
    PermissionScope {
        kind: now.kind,
        values: now
            .values
            .into_iter()
            .filter(|value| !held.values.contains(value))
            .collect(),
        unhashed: now
            .unhashed
            .into_iter()
            .filter(|host| !held.unhashed.contains(host))
            .collect(),
        programs: now
            .programs
            .into_iter()
            .filter(|program| !held.programs.iter().any(|old| covers(old, program)))
            .collect(),
    }
}

fn covers(old: &Program, new: &Program) -> bool {
    (&old.path, &old.args, &old.sha256) == (&new.path, &new.args, &new.sha256)
        && (old.wrapper || !new.wrapper)
}

fn scope_widens(before: &GrantedPermission, now: &GrantedPermission) -> bool {
    match (&now.scope, &before.scope) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(now), Some(before)) => {
            now.kind != before.kind
                || now
                    .values
                    .iter()
                    .any(|value| !before.values.contains(value))
                || now
                    .unhashed
                    .iter()
                    .any(|host| !before.unhashed.contains(host))
                || now
                    .programs
                    .iter()
                    .any(|program| !before.programs.iter().any(|old| covers(old, program)))
        }
    }
}

#[cfg(feature = "sandbox")]
pub(crate) fn effective(grant: &Grant, choice: &Choice) -> Grant {
    let mut effective = grant.clone();
    effective
        .permissions
        .retain(|p| !p.optional || choice.optional.contains(&p.permission));
    effective
}

#[cfg(feature = "sandbox")]
pub(crate) fn carry(old: &Grant, new: &Grant, choice: &Choice) -> Choice {
    let held = |name: &str| old.permissions.iter().find(|p| p.permission == name);
    let optional = new
        .permissions
        .iter()
        .filter(|now| now.optional)
        .filter(|now| match held(&now.permission) {
            Some(before) if before.optional => {
                choice.optional.contains(&now.permission) && !scope_widens(before, now)
            }
            Some(_) => true,
            None => false,
        })
        .map(|now| now.permission.clone())
        .collect();
    Choice {
        optional,
        entries: choice.entries.clone(),
    }
}

#[cfg(feature = "sandbox")]
pub(crate) fn check_choice(grant: &Grant, choice: &Choice) -> Result<(), GrantError> {
    match choice.optional.iter().find(|name| {
        !grant
            .permissions
            .iter()
            .any(|p| p.optional && &p.permission == *name)
    }) {
        Some(name) => Err(GrantError::NotOptional(name.clone())),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use proto::plugin::{Dependency, GrantedSchedule, ScopeKind};

    use super::super::derivation::tests::derived;

    use super::*;
    #[test]
    fn rewording_the_prompt_or_tier_keeps_an_approval() {
        let mut grant = derived(&["hestia:kernel/secrets@0.1.0"], "").unwrap();
        let none = crate::bundle::Bundle::default();
        let before = approval_digest("t", b"m", Some(b"w"), &none, &grant, None);
        grant.permissions[0].prompt = "Hestia's new wording".into();
        grant.permissions[0].tier = proto::plugin::Tier::Unrestricted;
        assert_eq!(
            before,
            approval_digest("t", b"m", Some(b"w"), &none, &grant, None)
        );
    }

    #[test]
    fn anything_the_user_would_approve_again_widens_a_grant() {
        use proto::plugin::{GrantedPermission, PermissionScope, Program};

        let program = |path: &str, args: &[&str], sha256: &str| Program {
            path: path.into(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            sha256: sha256.into(),
            ..Program::default()
        };
        let permission =
            |name: &str, kind, values: &[&str], programs: Vec<Program>| GrantedPermission {
                permission: name.into(),
                scope: Some(PermissionScope {
                    kind,
                    values: values.iter().map(|value| value.to_string()).collect(),
                    programs,
                    ..PermissionScope::default()
                }),
                ..GrantedPermission::default()
            };
        let before = Grant {
            permissions: vec![
                permission("net", ScopeKind::Hosts, &["a.example"], Vec::new()),
                permission(
                    "run",
                    ScopeKind::Programs,
                    &[],
                    vec![program("/bin/t", &[], "aa")],
                ),
                permission("ipc", ScopeKind::Endpoints, &["/run/a.sock"], Vec::new()),
                GrantedPermission {
                    optional: true,
                    ..permission("opt", ScopeKind::Hosts, &["a.example"], Vec::new())
                },
            ],
            contributes: vec!["hestia:servers/flavor".into()],
            requires: vec!["hestia:servers".into()],
            dependencies: vec![Dependency {
                id: "base".into(),
                range: "^1.0".into(),
            }],
            schedules: vec![GrantedSchedule {
                id: "nightly".into(),
                every: "1d".into(),
            }],
        };
        type Change = fn(&mut Grant);
        let schedule = |id: &str, every: &str| GrantedSchedule {
            id: id.into(),
            every: every.into(),
        };
        let dependency = |id: &str, range: &str| Dependency {
            id: id.into(),
            range: range.into(),
        };
        let as_optional = |permission: GrantedPermission| GrantedPermission {
            optional: true,
            ..permission
        };
        let widened: [(&str, Change, GrantAdditions); 17] = [
            (
                "a new schedule",
                |g| {
                    g.schedules.push(GrantedSchedule {
                        id: "extra".into(),
                        every: "1d".into(),
                    })
                },
                GrantAdditions {
                    schedules: vec![schedule("extra", "1d")],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a schedule that ticks more often",
                |g| g.schedules[0].every = "1h".into(),
                GrantAdditions {
                    schedules: vec![schedule("nightly", "1h")],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a new permission",
                |g| g.permissions.push(permission_named("extra")),
                GrantAdditions {
                    permissions: vec![permission_named("extra")],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a new dependency",
                |g| {
                    g.dependencies.push(Dependency {
                        id: "extra".into(),
                        range: "^1.0".into(),
                    })
                },
                GrantAdditions {
                    dependencies: vec![dependency("extra", "^1.0")],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a dependency on another range",
                |g| g.dependencies[0].range = "^2.0".into(),
                GrantAdditions {
                    dependencies: vec![dependency("base", "^2.0")],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a new required package",
                |g| g.requires.push("hestia:content".into()),
                GrantAdditions {
                    requires: vec!["hestia:content".into()],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a new export",
                |g| g.contributes.push("hestia:servers/on-stopped".into()),
                GrantAdditions {
                    contributes: vec!["hestia:servers/on-stopped".into()],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a new host",
                |g| {
                    g.permissions[0]
                        .scope
                        .as_mut()
                        .unwrap()
                        .values
                        .push("b.example".into())
                },
                GrantAdditions {
                    permissions: vec![permission(
                        "net",
                        ScopeKind::Hosts,
                        &["b.example"],
                        Vec::new(),
                    )],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a host that may now serve unchecked files",
                |g| {
                    g.permissions[0]
                        .scope
                        .as_mut()
                        .unwrap()
                        .unhashed
                        .push("a.example".into())
                },
                GrantAdditions {
                    permissions: vec![GrantedPermission {
                        permission: "net".into(),
                        scope: Some(PermissionScope {
                            kind: ScopeKind::Hosts,
                            unhashed: vec!["a.example".into()],
                            ..PermissionScope::default()
                        }),
                        ..GrantedPermission::default()
                    }],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a new endpoint",
                |g| {
                    g.permissions[2]
                        .scope
                        .as_mut()
                        .unwrap()
                        .values
                        .push("/run/b.sock".into())
                },
                GrantAdditions {
                    permissions: vec![permission(
                        "ipc",
                        ScopeKind::Endpoints,
                        &["/run/b.sock"],
                        Vec::new(),
                    )],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a program with another digest",
                |g| g.permissions[1].scope.as_mut().unwrap().programs[0].sha256 = "bb".into(),
                GrantAdditions {
                    permissions: vec![permission(
                        "run",
                        ScopeKind::Programs,
                        &[],
                        vec![program("/bin/t", &[], "bb")],
                    )],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a program with other arguments",
                |g| {
                    g.permissions[1].scope.as_mut().unwrap().programs[0]
                        .args
                        .push("-x".into())
                },
                GrantAdditions {
                    permissions: vec![permission(
                        "run",
                        ScopeKind::Programs,
                        &[],
                        vec![program("/bin/t", &["-x"], "aa")],
                    )],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a program that may now wrap the game",
                |g| g.permissions[1].scope.as_mut().unwrap().programs[0].wrapper = true,
                GrantAdditions {
                    permissions: vec![permission(
                        "run",
                        ScopeKind::Programs,
                        &[],
                        vec![Program {
                            wrapper: true,
                            ..program("/bin/t", &[], "aa")
                        }],
                    )],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a program at another path",
                |g| g.permissions[1].scope.as_mut().unwrap().programs[0].path = "/bin/u".into(),
                GrantAdditions {
                    permissions: vec![permission(
                        "run",
                        ScopeKind::Programs,
                        &[],
                        vec![program("/bin/u", &[], "aa")],
                    )],
                    ..GrantAdditions::default()
                },
            ),
            (
                "an optional permission that gains scope reports only the gained values",
                |g| {
                    g.permissions[3]
                        .scope
                        .as_mut()
                        .unwrap()
                        .values
                        .push("b.example".into())
                },
                GrantAdditions {
                    permissions: vec![as_optional(permission(
                        "opt",
                        ScopeKind::Hosts,
                        &["b.example"],
                        Vec::new(),
                    ))],
                    ..GrantAdditions::default()
                },
            ),
            (
                "an optional permission turned required",
                |g| g.permissions[3].optional = false,
                GrantAdditions {
                    permissions: vec![permission(
                        "opt",
                        ScopeKind::Hosts,
                        &["a.example"],
                        Vec::new(),
                    )],
                    ..GrantAdditions::default()
                },
            ),
            (
                "a declined optional permission turned required with a wider scope is reported in full",
                |g| {
                    let opt = &mut g.permissions[3];
                    opt.optional = false;
                    opt.scope.as_mut().unwrap().values.push("b.example".into());
                },
                GrantAdditions {
                    permissions: vec![permission(
                        "opt",
                        ScopeKind::Hosts,
                        &["a.example", "b.example"],
                        Vec::new(),
                    )],
                    ..GrantAdditions::default()
                },
            ),
        ];
        for (case, change, expected) in widened {
            let mut new = before.clone();
            change(&mut new);
            assert!(widens(&before, &new), "{case}");
            assert_eq!(additions(&before, &new), expected, "{case}");
        }
        let mut wider = before.clone();
        wider.permissions[0].scope.as_mut().unwrap().values =
            vec!["a.example".into(), "b.example".into()];
        wider.permissions[1]
            .scope
            .as_mut()
            .unwrap()
            .programs
            .push(program("/bin/u", &[], "cc"));
        wider.schedules[0].every = "1h".into();
        wider.requires.push("hestia:content".into());
        let added = additions(&before, &wider);
        assert_eq!(
            added.permissions.len(),
            2,
            "only the permissions that gained something"
        );
        assert_eq!(
            added.permissions[0].scope.as_ref().unwrap().values,
            ["b.example"],
            "only the gained values"
        );
        assert_eq!(
            added.permissions[1].scope.as_ref().unwrap().programs,
            [program("/bin/u", &[], "cc")]
        );
        assert_eq!(added.schedules.len(), 1);
        assert_eq!(added.requires, ["hestia:content"]);
        assert_eq!(
            additions(&before, &before.clone()),
            GrantAdditions::default()
        );
        assert!(!widens(&before, &before.clone()));
        let optional = |g: &mut Grant| {
            let mut extra = permission_named("extra");
            extra.optional = true;
            g.permissions.push(extra);
        };
        let mut with_optional = before.clone();
        optional(&mut with_optional);
        assert!(
            !widens(&before, &with_optional),
            "a new optional permission arrives declined and never widens"
        );
        let reported = additions(&before, &with_optional);
        assert!(!reported.widens());
        assert_eq!(reported.new_optional[0].permission, "extra");
        assert!(reported.permissions.is_empty());
        let mut required_now = with_optional.clone();
        required_now.permissions.last_mut().unwrap().optional = false;
        assert!(
            widens(&with_optional, &required_now),
            "an optional permission turned required may have been declined"
        );
        assert_eq!(
            additions(&with_optional, &required_now).permissions[0].permission,
            "extra"
        );
        assert!(!widens(&before, &Grant::default()), "dropping never widens");
        let mut wrapping = before.clone();
        wrapping.permissions[1].scope.as_mut().unwrap().programs[0].wrapper = true;
        assert!(
            !widens(&wrapping, &before),
            "a program that stops wrapping never widens"
        );
        let none = crate::bundle::Bundle::default();
        assert_ne!(
            approval_digest("t", b"m", Some(b"w"), &none, &before, None),
            approval_digest("t", b"m", Some(b"w"), &none, &wrapping, None),
            "the wrapper flag is part of the approval"
        );
        let mut slower = before.clone();
        slower.schedules[0].every = "7d".into();
        assert!(!widens(&before, &slower), "a rarer schedule never widens");
    }

    fn permission_named(name: &str) -> proto::plugin::GrantedPermission {
        proto::plugin::GrantedPermission {
            permission: name.into(),
            ..Default::default()
        }
    }
}
