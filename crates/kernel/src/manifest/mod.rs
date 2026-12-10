//! `plugin.toml` and what it declares.

pub(crate) mod commands;
pub(crate) mod contribute;

use std::collections::BTreeMap;

use proto::plugin::ScopeKind;
use serde::Deserialize;

use crate::grant::is_plain_name;
use crate::package::{is_locale, is_script};
use commands::DeclError;
pub use commands::{CommandDecl, ScheduleDecl};
use contribute::ContributeDecl;
pub use contribute::ContributeError;

pub const MANIFEST_MAX: u64 = 64 << 10;
pub const COMPONENT_MAX: u64 = 64 << 20;
pub(crate) const NAME_MAX: usize = 64;
pub const SUMMARY_MAX: usize = 200;
const VERSION_MAX: usize = 32;
const SCOPE_VALUES_MAX: usize = 64;
const SCOPE_VALUE_MAX: usize = 255;
const PROGRAM_ARGS_MAX: usize = 32;
const DEPENDENCIES_MAX: usize = 16;
const FILE_KEY_MAX: usize = 255;

/// Permissions come from the component (or `ui/hestia.json`), never from here, so the manifest
/// cannot ask for less or more than the code uses. An action naming a `command` is served by a
/// component exporting `hestia:kernel/commands`.
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    /// Must be the version the component imports and `ui/hestia.json` was built against; without
    /// it only those are compared with each other.
    #[serde(default)]
    pub api: Option<String>,
    #[serde(default)]
    pub permissions: BTreeMap<String, Scopes>,
    #[serde(default)]
    pub commands: Vec<CommandDecl>,
    #[serde(default)]
    pub schedules: Vec<ScheduleDecl>,
    #[serde(default)]
    pub contributes: ContributeDecl,
    /// Each value is a caret range of versions.
    #[serde(default)]
    pub dependencies: BTreeMap<String, String>,
    /// A PNG or WebP of the project, as a relative path; the package stores it as `icon.<ext>`.
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    /// A Markdown file of the project, as a relative path; the package stores it as `README.md`.
    #[serde(default)]
    pub readme: Option<String>,
    #[serde(default = "default_locale")]
    pub default_locale: String,
    /// The UI module's entry script, as a path inside the package; `ui/index.js` when absent.
    #[serde(default)]
    pub ui_entry: Option<String>,
}

fn default_locale() -> String {
    "en".to_owned()
}

#[derive(Deserialize, Default, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Scopes {
    pub optional: bool,
    pub hosts: Vec<String>,
    /// Of `hosts`, those that may serve a body nothing verifies.
    pub unhashed: Vec<String>,
    pub paths: Vec<String>,
    pub endpoints: Vec<String>,
    pub programs: Vec<ProgramEntry>,
    pub jvm: Vec<String>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    Linux,
    Windows,
    Macos,
}

impl Os {
    pub fn name(self) -> &'static str {
        match self {
            Os::Linux => "linux",
            Os::Windows => "windows",
            Os::Macos => "macos",
        }
    }

    pub fn is_current(self) -> bool {
        std::env::consts::OS == self.name()
    }
}

/// With no `os`, the entry applies to all of them.
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct ProgramEntry {
    pub path: String,
    #[serde(default)]
    pub args: Vec<String>,
    pub os: Option<Os>,
    /// May run the game through itself, seeing the session's account token.
    #[serde(default)]
    pub wrapper: bool,
}

impl Scopes {
    pub fn values(&self, kind: ScopeKind) -> &[String] {
        match kind {
            ScopeKind::Hosts => &self.hosts,
            ScopeKind::Paths => &self.paths,
            ScopeKind::Endpoints => &self.endpoints,
            ScopeKind::Jvm => &self.jvm,
            ScopeKind::Programs | ScopeKind::Entries => &[],
        }
    }

    pub fn listed(&self, kind: ScopeKind) -> usize {
        match kind {
            ScopeKind::Programs => self.programs.len(),
            ScopeKind::Entries => 0,
            _ => self.values(kind).len(),
        }
    }

    pub fn kinds(&self) -> impl Iterator<Item = ScopeKind> + '_ {
        [
            ScopeKind::Hosts,
            ScopeKind::Paths,
            ScopeKind::Endpoints,
            ScopeKind::Programs,
            ScopeKind::Jvm,
        ]
        .into_iter()
        .filter(|kind| self.listed(*kind) > 0)
    }

    fn within_bounds(&self) -> bool {
        let plain = |values: &[String]| {
            values.len() <= SCOPE_VALUES_MAX && values.iter().all(|v| is_plain(v, SCOPE_VALUE_MAX))
        };
        let program = |entry: &ProgramEntry| {
            is_plain(&entry.path, SCOPE_VALUE_MAX)
                && entry.args.len() <= PROGRAM_ARGS_MAX
                && entry.args.iter().all(|arg| is_plain(arg, SCOPE_VALUE_MAX))
        };
        [
            &self.hosts,
            &self.unhashed,
            &self.paths,
            &self.endpoints,
            &self.jvm,
        ]
        .into_iter()
        .all(|values| plain(values))
            && self.programs.len() <= SCOPE_VALUES_MAX
            && self.programs.iter().all(program)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("plugin.toml: {0}")]
    Syntax(#[from] toml::de::Error),
    #[error("plugin id '{0}' must be 1-64 lowercase letters, digits or '-', not starting with '-', and not a name Windows reserves or a route of the plugin manager")]
    Id(String),
    #[error("plugin id '{0}' is a command of the hestia CLI, which a plugin may not shadow")]
    Verb(String),
    #[error(transparent)]
    Declaration(#[from] DeclError),
    #[error(transparent)]
    Contribution(#[from] ContributeError),
    #[error("plugin name must be 1-{NAME_MAX} characters with no control or direction characters")]
    Name,
    #[error("the scope of '{0}' must list at most {SCOPE_VALUES_MAX} values of 1-{SCOPE_VALUE_MAX} characters (a program at most {PROGRAM_ARGS_MAX} arguments), with no control or direction characters")]
    Scope(String),
    #[error("dependency '{id}': {reason}")]
    Dependency { id: String, reason: String },
    #[error("plugin version '{0}' must be 1-{VERSION_MAX} letters, digits or '.+-'")]
    Version(String),
    #[error("plugin.toml api '{0}' must be a version such as 0.1.0")]
    Api(String),
    #[error("plugin.toml icon '{0}' must be a relative path of plain names, at most {FILE_KEY_MAX} bytes, ending in .png or .webp")]
    Icon(String),
    #[error("plugin.toml readme '{0}' must be a relative path of plain names, at most {FILE_KEY_MAX} bytes, ending in .md")]
    Readme(String),
    #[error("plugin summary must be 1-{SUMMARY_MAX} characters on one line with no control or direction characters")]
    Summary,
    #[error("plugin.toml default_locale '{0}' must be a BCP 47 tag such as en or pt-BR")]
    Locale(String),
    #[error("plugin.toml ui_entry '{0}' must be a relative path of plain names to a .js file under ui/ or assets/")]
    UiEntry(String),
}

pub(crate) const ICON_EXTENSIONS: &[&str] = &[".png", ".webp"];
pub(crate) const README_EXTENSIONS: &[&str] = &[".md"];

/// A relative path of plain names inside the project, ending in one of `extensions`.
pub(crate) fn is_file_key(key: &str, extensions: &[&str]) -> bool {
    key.len() <= FILE_KEY_MAX
        && extensions.iter().any(|extension| key.ends_with(extension))
        && key
            .split('/')
            .all(|name| is_plain_name(name) && is_plain(name, FILE_KEY_MAX))
}

impl Manifest {
    fn check_dependencies(&self) -> Result<(), ManifestError> {
        let refuse = |id: &str, reason: &str| ManifestError::Dependency {
            id: id.to_owned(),
            reason: reason.to_owned(),
        };
        if self.dependencies.len() > DEPENDENCIES_MAX {
            return Err(refuse(
                "",
                &format!("a plugin may depend on at most {DEPENDENCIES_MAX} others"),
            ));
        }
        for (id, range) in &self.dependencies {
            if !crate::id::is_plugin(id) {
                return Err(refuse(id, "not a plugin id"));
            }
            if *id == self.id {
                return Err(refuse(id, "a plugin cannot depend on itself"));
            }
            if !range.starts_with('^') || semver::VersionReq::parse(range).is_err() {
                return Err(refuse(id, "write a caret range such as \"^1.2\""));
            }
        }
        Ok(())
    }

    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        let manifest: Manifest = toml::from_str(text)?;
        if !crate::id::is_plugin(&manifest.id) {
            return Err(ManifestError::Id(manifest.id));
        }
        if proto::naming::CLI_VERBS.contains(&manifest.id.as_str()) {
            return Err(ManifestError::Verb(manifest.id));
        }
        commands::validate(&manifest.commands, &manifest.schedules)?;
        contribute::validate(&manifest.contributes, &manifest.commands)?;
        if !is_plain(manifest.name.trim(), NAME_MAX) {
            return Err(ManifestError::Name);
        }
        if let Some((permission, _)) = manifest
            .permissions
            .iter()
            .find(|(_, scopes)| !scopes.within_bounds())
        {
            return Err(ManifestError::Scope(permission.clone()));
        }
        manifest.check_dependencies()?;
        let version = &manifest.version;
        let version_ok = (1..=VERSION_MAX).contains(&version.len())
            && version
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-'));
        if !version_ok {
            return Err(ManifestError::Version(manifest.version));
        }
        if let Some(api) = manifest
            .api
            .as_ref()
            .filter(|api| semver::Version::parse(api).is_err())
        {
            return Err(ManifestError::Api(api.clone()));
        }
        if let Some(key) = manifest
            .icon
            .as_ref()
            .filter(|key| !is_file_key(key, ICON_EXTENSIONS))
        {
            return Err(ManifestError::Icon(key.clone()));
        }
        if let Some(key) = manifest
            .readme
            .as_ref()
            .filter(|key| !is_file_key(key, README_EXTENSIONS))
        {
            return Err(ManifestError::Readme(key.clone()));
        }
        if manifest
            .summary
            .as_ref()
            .is_some_and(|summary| !is_plain(summary.trim(), SUMMARY_MAX))
        {
            return Err(ManifestError::Summary);
        }
        if !is_locale(&manifest.default_locale) {
            return Err(ManifestError::Locale(manifest.default_locale));
        }
        if let Some(path) = manifest.ui_entry.as_ref().filter(|path| !is_script(path)) {
            return Err(ManifestError::UiEntry(path.clone()));
        }
        Ok(manifest)
    }
}

// Control characters could move the cursor over other rows; direction and zero-width marks
// could reorder or hide what the user reads.
pub fn is_plain(text: &str, max: usize) -> bool {
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{061C}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}')
            || matches!(c, '\u{2060}'..='\u{2069}' | '\u{FEFF}')
    };
    !text.is_empty() && text.chars().count() <= max && !text.chars().any(hidden)
}

#[cfg(test)]
mod tests {
    use super::ContributeError;
    use super::{Manifest, ManifestError};

    const HEAD: &str = "id = \"t\"\nname = \"t\"\nversion = \"1\"\n";

    #[test]
    fn a_ui_entry_is_a_script_inside_the_bundle() {
        for (entry, accepted) in [
            ("ui/main.js", true),
            ("assets/app/main.js", true),
            ("../ui/main.js", false),
            ("ui/../main.js", false),
            ("/ui/main.js", false),
            ("ui\\main.js", false),
            ("C:/ui/main.js", false),
            ("ui/main.txt", false),
            ("main.js", false),
            ("messages/en.js", false),
        ] {
            let parsed = Manifest::parse(&format!("{HEAD}ui_entry = {entry:?}\n"));
            assert_eq!(parsed.is_ok(), accepted, "{entry}: {parsed:?}");
        }
    }

    #[test]
    fn contributions_are_checked_where_they_are_declared() {
        let valid = format!(
            "{HEAD}[[commands]]\nname = \"scan\"\n\
             [[contributes.pages]]\nid = \"overview\"\ntitle = \"Overview\"\nslot = \"nav\"\n\
             [[contributes.pages]]\nid = \"health\"\ntitle = \"Health\"\nslot = \"entry\"\nkind = \"server\"\n\
             [[contributes.actions]]\nid = \"scan\"\ntitle = \"Scan\"\ntarget = \"server\"\nicon = \"magnifying-glass\"\ncommand = \"scan\"\n\
             [[contributes.widgets]]\nid = \"status\"\ntitle = \"Status\"\ntarget = \"library\"\n"
        );
        let contributes = Manifest::parse(&valid).unwrap().contributes;
        assert_eq!(
            (
                contributes.pages.len(),
                contributes.actions.len(),
                contributes.widgets.len()
            ),
            (2, 1, 1)
        );

        let page = "[[contributes.pages]]\nid = \"p\"\ntitle = \"P\"\n";
        let widgets: String = (0..9)
            .map(|n| {
                format!(
                    "[[contributes.widgets]]\nid = \"w{n}\"\ntitle = \"W\"\ntarget = \"library\"\n"
                )
            })
            .collect();
        let action = "[[contributes.actions]]\nid = \"a\"\ntitle = \"A\"\ntarget = \"library\"\n";
        type Refusal = fn(&ManifestError) -> bool;
        let refused: [(String, &str, Refusal); 9] = [
            (
                format!("{page}slot = \"entry\"\n"),
                "an entry page with no kind",
                |e| matches!(e, ManifestError::Contribution(ContributeError::Kind(_))),
            ),
            (
                format!("{page}slot = \"nav\"\nkind = \"server\"\n"),
                "a kind on a page that is not an entry tab",
                |e| matches!(e, ManifestError::Contribution(ContributeError::Kind(_))),
            ),
            (
                format!("{page}slot = \"sidebar\"\n"),
                "an unknown slot",
                |e| matches!(e, ManifestError::Syntax(_)),
            ),
            (
                format!("{page}slot = \"nav\"\n{page}slot = \"detail\"\n"),
                "a duplicate page id",
                |e| {
                    matches!(
                        e,
                        ManifestError::Contribution(ContributeError::Duplicate { .. })
                    )
                },
            ),
            (
                format!("{page}slot = \"nav\"\nroute = \"/x\"\n"),
                "an unknown key",
                |e| matches!(e, ManifestError::Syntax(_)),
            ),
            (
                "[[contributes.pages]]\nid = \"Up\"\ntitle = \"P\"\nslot = \"nav\"\n".to_owned(),
                "an id that is not a plain name",
                |e| matches!(e, ManifestError::Contribution(ContributeError::Id { .. })),
            ),
            (
                "[[contributes.pages]]\nid = \"p\"\ntitle = \"\"\nslot = \"nav\"\n".to_owned(),
                "an empty title",
                |e| matches!(e, ManifestError::Contribution(ContributeError::Title(_))),
            ),
            (
                format!("{action}icon = \"Bad Icon\"\n"),
                "an icon that is not a plain name",
                |e| matches!(e, ManifestError::Contribution(ContributeError::Icon(_))),
            ),
            (widgets, "more widgets than allowed", |e| {
                matches!(
                    e,
                    ManifestError::Contribution(ContributeError::TooMany { .. })
                )
            }),
        ];
        for (extra, case, expected) in refused {
            let error = Manifest::parse(&format!("{HEAD}{extra}")).unwrap_err();
            assert!(expected(&error), "{case}: {error}");
        }

        let undeclared =
            Manifest::parse(&format!("{HEAD}{action}command = \"nope\"\n")).unwrap_err();
        assert!(
            matches!(
                undeclared,
                ManifestError::Contribution(ContributeError::Command { .. })
            ),
            "{undeclared}"
        );
    }
}
