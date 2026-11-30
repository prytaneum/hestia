use std::collections::HashSet;

use proto::error::EntryKind;
use proto::plugin::{ActionSpec, ContributeTarget, Contributes, PageSlot, PageSpec, WidgetSpec};
use serde::Deserialize;

#[cfg(feature = "sandbox")]
use crate::bundle::UiModule;
use crate::commands::{name_ok, CommandDecl, NAME_MAX as ID_MAX};
use crate::manifest::{is_plain, NAME_MAX};

const PAGES_MAX: usize = 16;
const ACTIONS_MAX: usize = 32;
const WIDGETS_MAX: usize = 8;

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ContributeDecl {
    pub pages: Vec<PageDecl>,
    pub actions: Vec<ActionDecl>,
    pub widgets: Vec<WidgetDecl>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct PageDecl {
    pub id: String,
    pub title: String,
    pub slot: PageSlot,
    #[serde(default)]
    pub kind: Option<EntryKind>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct ActionDecl {
    pub id: String,
    pub title: String,
    pub target: ContributeTarget,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub command: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct WidgetDecl {
    pub id: String,
    pub title: String,
    pub target: ContributeTarget,
}

#[derive(Debug, thiserror::Error)]
pub enum ContributeError {
    #[error("a plugin may contribute at most {max} {kind}s")]
    TooMany { kind: &'static str, max: usize },
    #[error("the id of a contributed {kind} must be 1-{ID_MAX} lowercase letters, digits or '-', not starting with '-': '{id}'")]
    Id { kind: &'static str, id: String },
    #[error("{kind} '{id}' is declared twice")]
    Duplicate { kind: &'static str, id: String },
    #[error("the title of '{0}' must be 1-{NAME_MAX} characters with no control or direction characters")]
    Title(String),
    #[error("page '{0}' takes a kind exactly when its slot is entry")]
    Kind(String),
    #[error("the icon of action '{0}' must be a name of lowercase letters, digits or '-'")]
    Icon(String),
    #[error("action '{action}' runs the command '{command}', which plugin.toml does not declare")]
    Command { action: String, command: String },
    #[error("action '{0}' runs a command, but the package has no component to run it")]
    NoComponent(String),
    #[error("{kind} '{id}' is declared in plugin.toml, but ui/hestia.json does not register it")]
    Unserved { kind: &'static str, id: String },
    #[error("ui/hestia.json registers {kind} '{id}', which plugin.toml does not declare")]
    Unlisted { kind: &'static str, id: String },
}

fn check<'a>(
    kind: &'static str,
    max: usize,
    ids: impl ExactSizeIterator<Item = &'a str>,
) -> Result<(), ContributeError> {
    if ids.len() > max {
        return Err(ContributeError::TooMany { kind, max });
    }
    let mut seen = HashSet::new();
    for id in ids {
        if !name_ok(id) {
            return Err(ContributeError::Id {
                kind,
                id: id.to_owned(),
            });
        }
        if !seen.insert(id) {
            return Err(ContributeError::Duplicate {
                kind,
                id: id.to_owned(),
            });
        }
    }
    Ok(())
}

impl ContributeDecl {
    pub fn spec(&self) -> Contributes {
        Contributes {
            pages: self
                .pages
                .iter()
                .map(|page| PageSpec {
                    id: page.id.clone(),
                    title: page.title.clone(),
                    slot: page.slot,
                    kind: page.kind,
                })
                .collect(),
            actions: self
                .actions
                .iter()
                .map(|action| ActionSpec {
                    id: action.id.clone(),
                    title: action.title.clone(),
                    target: action.target,
                    icon: action.icon.clone(),
                    command: action.command.clone(),
                })
                .collect(),
            widgets: self
                .widgets
                .iter()
                .map(|widget| WidgetSpec {
                    id: widget.id.clone(),
                    title: widget.title.clone(),
                    target: widget.target,
                })
                .collect(),
        }
    }
}

pub(crate) fn validate(
    contributes: &ContributeDecl,
    commands: &[CommandDecl],
) -> Result<(), ContributeError> {
    check(
        "page",
        PAGES_MAX,
        contributes.pages.iter().map(|p| p.id.as_str()),
    )?;
    check(
        "action",
        ACTIONS_MAX,
        contributes.actions.iter().map(|a| a.id.as_str()),
    )?;
    check(
        "widget",
        WIDGETS_MAX,
        contributes.widgets.iter().map(|w| w.id.as_str()),
    )?;
    let titles = contributes
        .pages
        .iter()
        .map(|p| (&p.id, &p.title))
        .chain(contributes.actions.iter().map(|a| (&a.id, &a.title)))
        .chain(contributes.widgets.iter().map(|w| (&w.id, &w.title)));
    for (id, title) in titles {
        if !is_plain(title.trim(), NAME_MAX) {
            return Err(ContributeError::Title(id.clone()));
        }
    }
    for page in &contributes.pages {
        if (page.slot == PageSlot::Entry) != page.kind.is_some() {
            return Err(ContributeError::Kind(page.id.clone()));
        }
    }
    for action in &contributes.actions {
        if action.icon.as_deref().is_some_and(|icon| !name_ok(icon)) {
            return Err(ContributeError::Icon(action.id.clone()));
        }
        if let Some(command) = action
            .command
            .as_ref()
            .filter(|command| !commands.iter().any(|c| &c.name == *command))
        {
            return Err(ContributeError::Command {
                action: action.id.clone(),
                command: command.clone(),
            });
        }
    }
    Ok(())
}

#[cfg(feature = "sandbox")]
fn page_kind(slot: PageSlot) -> &'static str {
    match slot {
        PageSlot::Nav => "nav page",
        PageSlot::Entry => "entry page",
        PageSlot::Detail => "detail page",
    }
}

/// A page, a widget and an action with no `command` are served only by a module, so the
/// declared and the registered sets must be the same; an action with a `command` needs a
/// component.
#[cfg(feature = "sandbox")]
pub(crate) fn served(
    contributes: &ContributeDecl,
    module: Option<&UiModule>,
    component: bool,
) -> Result<(), ContributeError> {
    if !component {
        if let Some(action) = contributes.actions.iter().find(|a| a.command.is_some()) {
            return Err(ContributeError::NoComponent(action.id.clone()));
        }
    }
    let declared: Vec<(&'static str, &str)> = contributes
        .pages
        .iter()
        .map(|page| (page_kind(page.slot), page.id.as_str()))
        .chain(
            contributes
                .widgets
                .iter()
                .map(|w| ("widget", w.id.as_str())),
        )
        .chain(
            contributes
                .actions
                .iter()
                .filter(|action| action.command.is_none())
                .map(|action| ("action", action.id.as_str())),
        )
        .collect();
    let registered: Vec<(&'static str, &str)> = module
        .map(|module| {
            let registered = &module.contributions;
            let pages = [
                (PageSlot::Nav, &registered.pages.nav),
                (PageSlot::Entry, &registered.pages.entry),
                (PageSlot::Detail, &registered.pages.detail),
            ];
            pages
                .into_iter()
                .flat_map(|(slot, ids)| ids.iter().map(move |id| (page_kind(slot), id.as_str())))
                .chain(registered.widgets.iter().map(|id| ("widget", id.as_str())))
                .chain(registered.actions.iter().map(|id| ("action", id.as_str())))
                .collect()
        })
        .unwrap_or_default();
    if let Some((kind, id)) = declared.iter().find(|one| !registered.contains(one)) {
        return Err(ContributeError::Unserved {
            kind,
            id: (*id).to_owned(),
        });
    }
    match registered.iter().find(|one| !declared.contains(one)) {
        Some((kind, id)) => Err(ContributeError::Unlisted {
            kind,
            id: (*id).to_owned(),
        }),
        None => Ok(()),
    }
}
