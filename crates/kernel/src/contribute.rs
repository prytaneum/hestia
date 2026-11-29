use proto::plugin::{Contributes, PageSlot};

use crate::commands::{name_ok, unique, CommandDecl, DeclError};
use crate::manifest::{is_plain, NAME_MAX};

const PAGES_MAX: usize = 16;
const ACTIONS_MAX: usize = 32;
const WIDGETS_MAX: usize = 8;

#[derive(Debug, thiserror::Error)]
pub enum ContributeError {
    #[error(transparent)]
    Id(#[from] DeclError),
    #[error("a plugin may contribute at most {PAGES_MAX} pages, {ACTIONS_MAX} actions and {WIDGETS_MAX} widgets")]
    TooMany,
    #[error("the title of '{0}' must be 1-{NAME_MAX} characters with no control or direction characters")]
    Title(String),
    #[error("page '{0}' takes a kind exactly when its slot is entry")]
    Kind(String),
    #[error("the icon of action '{0}' must be a name of lowercase letters, digits or '-'")]
    Icon(String),
    #[error("action '{action}' runs the command '{command}', which plugin.toml does not declare")]
    Command { action: String, command: String },
}

/// Whether a component serves a declared command is [`crate::grant::derive`]'s check.
pub(crate) fn validate(
    contributes: &Contributes,
    commands: &[CommandDecl],
) -> Result<(), ContributeError> {
    if contributes.pages.len() > PAGES_MAX
        || contributes.actions.len() > ACTIONS_MAX
        || contributes.widgets.len() > WIDGETS_MAX
    {
        return Err(ContributeError::TooMany);
    }
    unique(contributes.pages.iter().map(|p| p.id.as_str()))?;
    unique(contributes.actions.iter().map(|a| a.id.as_str()))?;
    unique(contributes.widgets.iter().map(|w| w.id.as_str()))?;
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
