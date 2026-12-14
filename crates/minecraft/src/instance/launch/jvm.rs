use std::path::Path;

use super::arguments::render;
use super::legacy;
use super::placeholders::Placeholders;
use crate::instance::meta::VersionInfo;
use crate::instance::rules::Environment;

const MANAGED: &[&str] = &[
    "-Xmx",
    "-cp",
    "-classpath",
    "--class-path",
    "-Djava.library.path=",
    "-Dlog4j.configurationFile=",
    "-Dminecraft.launcher.brand=",
    "-Dminecraft.launcher.version=",
];

pub(crate) struct JvmOptions<'a> {
    pub memory_max: u32,
    pub log_config: Option<&'a Path>,
    pub user: &'a [String],
}

pub(crate) fn arguments(
    info: &VersionInfo,
    environment: &Environment,
    placeholders: &Placeholders,
    options: &JvmOptions<'_>,
) -> Vec<String> {
    let mut arguments = match info.arguments.as_ref() {
        Some(arguments) if !arguments.jvm.is_empty() => {
            render(&arguments.jvm, environment, placeholders)
        }
        _ => legacy::jvm_defaults(placeholders),
    };
    arguments.push(format!("-Xmx{}M", options.memory_max));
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
