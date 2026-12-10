//! What a person is shown and asked before a plugin gets anything.

use anyhow::{bail, Context, Result};
use clap::Args;
use client::Client;
use proto::plugin::{
    Choice, EntryScope, Grant, GrantedPermission, Inspection, PermissionScope, PluginInfo,
    PluginState, Tier,
};

use crate::ui::{self, View};

#[derive(Args, Default, Clone)]
pub struct EntryArgs {
    /// Let it reach this server or instance; repeat for more
    #[arg(long = "entry", value_name = "ENTRY", conflicts_with = "all_entries")]
    entries: Vec<String>,
    /// Let it reach every server and instance
    #[arg(long)]
    all_entries: bool,
}

impl EntryArgs {
    pub(super) fn scope(self) -> Option<EntryScope> {
        match (self.all_entries, self.entries.is_empty()) {
            (false, true) => None,
            (all, _) => Some(EntryScope {
                all,
                ids: self.entries,
            }),
        }
    }
}

#[derive(Args, Clone)]
pub struct ChoiceArgs {
    /// Grant an optional permission; none is granted unless named
    #[arg(long = "optional", value_name = "PERMISSION")]
    optional: Vec<String>,
    #[command(flatten)]
    entries: EntryArgs,
}

pub(super) fn state_name(state: PluginState) -> &'static str {
    match state {
        PluginState::Enabled => "enabled",
        PluginState::Disabled => "disabled",
        PluginState::Failed => "failed",
        PluginState::MissingDependency => "missing dependency",
    }
}

fn quoted(token: &str) -> String {
    match token.contains(|c: char| c.is_whitespace() || c == '"') {
        true => format!("\"{}\"", token.replace('"', "\\\"")),
        false => token.to_owned(),
    }
}

fn scope_text(scope: &PermissionScope) -> String {
    let hosts = scope.values.iter().map(|value| {
        match scope
            .unhashed
            .iter()
            .any(|host| host.eq_ignore_ascii_case(value))
        {
            true => format!("{value} (no checksum)"),
            false => value.clone(),
        }
    });
    let programs = scope.programs.iter().map(|program| {
        let command = [program.path.as_str()]
            .into_iter()
            .chain(program.args.iter().map(String::as_str))
            .map(quoted)
            .collect::<Vec<_>>()
            .join(" ");
        match program.wrapper {
            true => format!(
                "{command} - may run the game through it, which sees your session (account token)"
            ),
            false => command,
        }
    });
    hosts.chain(programs).collect::<Vec<_>>().join(", ")
}

fn permission_rows(permissions: &[&GrantedPermission]) -> Vec<Vec<String>> {
    permissions
        .iter()
        .map(|p| {
            let tier = match p.tier {
                Tier::Sandboxed => "sandboxed",
                Tier::Unrestricted => "UNRESTRICTED",
            };
            let scope = match (&p.scope, p.entries) {
                (Some(scope), _) => scope_text(scope),
                (None, true) => "the entries you choose".to_owned(),
                (None, false) => String::new(),
            };
            vec![p.permission.clone(), tier.into(), scope, p.prompt.clone()]
        })
        .collect()
}

fn show_grant(inspection: &Inspection) -> Result<()> {
    let mut details = vec![
        ("Plugin", format!("{} ({})", inspection.name, inspection.id)),
        ("Version", inspection.version.clone()),
    ];
    if let Some(signer) = &inspection.signer {
        let standing = match signer.official {
            true => "Hestia (official)",
            false => "its author, not Hestia",
        };
        details.push(("Repository", signer.repository.clone()));
        details.push((
            "Signed by",
            format!("{standing}, key {}", signer.fingerprint),
        ));
    }
    ui::show(View::detail(details))?;
    for warning in &inspection.warnings {
        ui::show(View::note(format!("{warning}: {}", warning.hint())))?;
    }
    let grant = &inspection.grant;
    let (optional, required): (Vec<_>, Vec<_>) = grant.permissions.iter().partition(|p| p.optional);
    if required.is_empty() {
        ui::show(View::note("it asks for no required permissions"))?;
    } else {
        ui::show(View::table(
            "permissions",
            ["PERMISSION", "TIER", "SCOPE", "ALLOWS"],
            permission_rows(&required),
        ))?;
    }
    if !optional.is_empty() {
        ui::show(View::table(
            "optional permissions, declined unless you grant them",
            ["PERMISSION", "TIER", "SCOPE", "ALLOWS"],
            permission_rows(&optional),
        ))?;
    }
    if !grant.schedules.is_empty() {
        let rows = grant
            .schedules
            .iter()
            .map(|schedule| vec![schedule.id.clone(), schedule.every.clone()])
            .collect();
        ui::show(View::table(
            "it wakes itself without being asked",
            ["SCHEDULE", "EVERY"],
            rows,
        ))?;
    }
    if !grant.requires.is_empty() {
        ui::show(View::line(format!(
            "it needs: {}",
            grant.requires.join(", ")
        )))?;
    }
    if !grant.dependencies.is_empty() {
        let needs: Vec<String> = grant
            .dependencies
            .iter()
            .map(|dependency| format!("{} {}", dependency.id, dependency.range))
            .collect();
        ui::show(View::line(format!(
            "it needs plugins: {}",
            needs.join(", ")
        )))?;
    }
    Ok(())
}

pub(super) fn show_plan(inspection: &Inspection) -> Result<()> {
    for planned in &inspection.plan {
        ui::show(View::note(format!(
            "it also installs {}, which it needs, with no optional permissions and no entries; \
             grant them later with `hestia plugin grant` and `hestia plugin entries`",
            planned.id
        )))?;
        show_grant(planned)?;
    }
    show_grant(inspection)
}

pub(super) fn approve(question: &str, yes: bool) -> Result<()> {
    if !yes
        && !ui::confirm(question, "approve", "cancel")
            .context("pass --yes to approve without a prompt")?
    {
        bail!("cancelled");
    }
    Ok(())
}

pub(super) async fn pick_entries(client: &Client) -> Result<EntryScope> {
    let options = [
        "none yet".to_owned(),
        "every server and instance".to_owned(),
        "choose which".to_owned(),
    ];
    match ui::prompt_select("Which servers and instances may it reach", &options)? {
        0 => Ok(EntryScope::default()),
        1 => Ok(EntryScope {
            all: true,
            ids: Vec::new(),
        }),
        _ => {
            let mut labels = Vec::new();
            let mut ids = Vec::new();
            for server in client.server().list().await? {
                labels.push(format!("server {}", server.name));
                ids.push(server.id);
            }
            for instance in client.instance().list().await? {
                labels.push(format!("instance {}", instance.name));
                ids.push(instance.id);
            }
            if labels.is_empty() {
                bail!("there is no server or instance to choose from");
            }
            let chosen = ui::multi_select("Entries it may reach", &labels)?;
            Ok(EntryScope {
                all: false,
                ids: chosen.into_iter().map(|index| ids[index].clone()).collect(),
            })
        }
    }
}

pub(super) async fn choose(
    client: &Client,
    grant: &Grant,
    args: ChoiceArgs,
    yes: bool,
) -> Result<Choice> {
    let ask = ui::is_interactive() && !yes;
    let mut optional = args.optional;
    if ask {
        let named = optional.clone();
        for p in grant
            .permissions
            .iter()
            .filter(|p| p.optional && !named.contains(&p.permission))
        {
            if ui::prompt_confirm(&format!(
                "Grant the optional {}: {}?",
                p.permission, p.prompt
            ))? {
                optional.push(p.permission.clone());
            }
        }
    }
    let takes_entries = grant
        .permissions
        .iter()
        .any(|p| p.entries && (!p.optional || optional.contains(&p.permission)));
    let entries = match args.entries.scope() {
        Some(scope) => scope,
        None if takes_entries && ask => pick_entries(client).await?,
        None => EntryScope::default(),
    };
    Ok(Choice { optional, entries })
}

pub(super) fn show_granted(plugin: &PluginInfo) -> Result<()> {
    let optional = match plugin.optional.is_empty() {
        true => "none".to_owned(),
        false => plugin.optional.join(", "),
    };
    ui::show(View::note(format!(
        "optional permissions granted: {optional}"
    )))?;
    if let Some(scope) = &plugin.entries {
        ui::show(View::note(format!("it may reach {}", entries_text(scope))))?;
    }
    Ok(())
}

pub(super) fn entries_text(scope: &EntryScope) -> String {
    match (scope.all, scope.ids.len()) {
        (true, _) => "every server and instance".to_owned(),
        (false, 0) => "no server or instance".to_owned(),
        (false, count) => format!("{count} server or instance entries"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proto::plugin::Program;

    #[test]
    fn the_scope_shows_unchecked_hosts_and_program_arguments() {
        let hosts = PermissionScope {
            values: vec!["api.example".into(), "files.example".into()],
            unhashed: vec!["files.example".into()],
            ..Default::default()
        };
        assert_eq!(
            scope_text(&hosts),
            "api.example, files.example (no checksum)"
        );
        let programs = PermissionScope {
            programs: vec![Program {
                path: "/usr/bin/tool".into(),
                args: vec!["--all".into(), "-x".into()],
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(scope_text(&programs), "/usr/bin/tool --all -x");
        let spaced = PermissionScope {
            programs: vec![Program {
                path: r"C:\Program Files\x".into(),
                args: vec!["--flag".into(), "a b".into(), r#"say "hi""#.into()],
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            scope_text(&spaced),
            r#""C:\Program Files\x" --flag "a b" "say \"hi\"""#
        );
        let wrapping = PermissionScope {
            programs: vec![Program {
                path: "/usr/bin/gamemoderun".into(),
                wrapper: true,
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            scope_text(&wrapping),
            "/usr/bin/gamemoderun - may run the game through it, which sees your session (account token)"
        );
    }
}
