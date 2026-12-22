use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::core::fs;
use crate::game::{Argument, Environment, GameError, Library, VersionInfo, allows};

const MANAGED: &[&str] = &[
    "-Xmx",
    "-cp",
    "-classpath",
    "--class-path",
    "-Djava.library.path=",
    "-Dlog4j.configurationFile=",
    "-Dminecraft.launcher.brand=",
    "-Dminecraft.launcher.version=",
    "-Dstdout.encoding=",
    "-Dstderr.encoding=",
];

const OUTPUT_ENCODING: [&str; 2] = ["-Dstdout.encoding=UTF-8", "-Dstderr.encoding=UTF-8"];

pub(super) struct JvmOptions<'a> {
    pub memory_max: u32,
    pub log_config: Option<&'a Path>,
    pub user: &'a [String],
}

pub(super) fn jvm_arguments(
    info: &VersionInfo,
    environment: &Environment,
    placeholders: &Placeholders,
    options: &JvmOptions<'_>,
) -> Vec<String> {
    let declared = info
        .arguments
        .as_ref()
        .map_or(&[][..], |arguments| arguments.jvm.as_slice());
    let mut arguments = if declared.iter().any(declares_classpath) {
        Vec::new()
    } else {
        legacy_jvm_defaults(placeholders)
    };
    arguments.extend(render(declared, environment, placeholders));
    arguments.push(format!("-Xmx{}M", options.memory_max));
    arguments.extend(OUTPUT_ENCODING.map(str::to_owned));
    if let (Some(config), Some(path)) = (info.log_config(), options.log_config) {
        arguments.push(config.argument.replace("${path}", &path.to_string_lossy()));
    }
    for argument in options.user {
        if MANAGED.iter().any(|managed| argument.starts_with(managed)) {
            tracing::warn!(%argument, "ignoring launcher-managed JVM argument");
        } else {
            arguments.push(argument.clone());
        }
    }
    arguments
}

pub(super) fn render(
    arguments: &[Argument],
    environment: &Environment,
    placeholders: &Placeholders,
) -> Vec<String> {
    let mut rendered = Vec::new();
    for argument in arguments {
        match argument {
            Argument::Plain(value) => rendered.push(placeholders.substitute(value)),
            Argument::Conditional { rules, value } => {
                if allows(Some(rules), environment) {
                    rendered.extend(
                        value
                            .values()
                            .iter()
                            .map(|value| placeholders.substitute(value)),
                    );
                }
            }
        }
    }
    rendered
}

fn declares_classpath(argument: &Argument) -> bool {
    match argument {
        Argument::Plain(value) => value == CLASSPATH,
        Argument::Conditional { value, .. } => {
            value.values().iter().any(|value| value == CLASSPATH)
        }
    }
}

const CLASSPATH: &str = "${classpath}";

const JVM_DEFAULTS: &[&str] = &[
    "-Djava.library.path=${natives_directory}",
    "-cp",
    "${classpath}",
];

fn legacy_jvm_defaults(placeholders: &Placeholders) -> Vec<String> {
    JVM_DEFAULTS
        .iter()
        .map(|argument| placeholders.substitute(argument))
        .collect()
}

pub(super) fn legacy_game_arguments(arguments: &str, placeholders: &Placeholders) -> Vec<String> {
    arguments
        .split(' ')
        .filter(|argument| !argument.is_empty())
        .map(|argument| placeholders.substitute(argument))
        .collect()
}

pub(crate) fn classpath(
    libraries: &[Library],
    root: &Path,
    environment: &Environment,
    game_jar: PathBuf,
) -> Result<Vec<PathBuf>, GameError> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for library in libraries
        .iter()
        .filter(|library| library.include_in_classpath)
        .filter(|library| allows(library.rules.as_deref(), environment))
    {
        let Some(artifact) = library.artifact() else {
            continue;
        };
        let relative = artifact
            .path
            .as_deref()
            .ok_or_else(|| GameError::UnsafePath(library.name.clone()))?;
        let path = fs::contained(Path::new(relative))
            .map(|relative| root.join(relative))
            .ok_or_else(|| GameError::UnsafePath(relative.to_owned()))?;
        if seen.insert(path.clone()) {
            entries.push(path);
        }
    }
    entries.push(game_jar);
    Ok(entries)
}

pub(super) struct Placeholders {
    values: HashMap<&'static str, String>,
}

impl Placeholders {
    pub(super) fn new() -> Self {
        Self {
            values: HashMap::new(),
        }
    }

    pub(super) fn set(&mut self, key: &'static str, value: impl Into<String>) {
        self.values.insert(key, value.into());
    }

    pub(super) fn substitute(&self, argument: &str) -> String {
        let mut out = String::with_capacity(argument.len());
        let mut rest = argument;
        while let Some(start) = rest.find("${") {
            out.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            match after.find('}') {
                Some(end) => {
                    let key = &after[..end];
                    match self.values.get(key) {
                        Some(value) => out.push_str(value),
                        None => out.push_str(&rest[start..start + 2 + end + 1]),
                    }
                    rest = &after[end + 1..];
                }
                None => {
                    out.push_str(&rest[start..]);
                    rest = "";
                }
            }
        }
        out.push_str(rest);
        out
    }
}
