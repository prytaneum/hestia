use std::path::{Path, PathBuf};

use super::arguments::render;
use super::classpath::classpath;
use super::jvm::{self, JvmOptions};
use super::legacy;
use super::placeholders::Placeholders;
use super::session::{ACCESS_TOKEN, SESSION};
use super::{Credentials, LaunchSpec};
use crate::auth::CLIENT_ID;
use crate::host::Os;
use crate::instance::install::InstalledVersion;
use crate::instance::loader::ResolvedVersion;
use crate::instance::rules::{Environment, Features};
use crate::instance::settings::LaunchDefaults;
use crate::instance::{Instance, InstanceError, InstancePaths, Resolution};
use crate::java::Runtime;

const LAUNCHER_NAME: &str = "hestia";
const USER_TYPE: &str = "msa";
const XUID: &str = "0";

pub(crate) struct Prepare<'a> {
    pub paths: &'a InstancePaths,
    pub resolved: &'a ResolvedVersion,
    pub installed: &'a InstalledVersion,
    pub runtime: &'a Runtime,
    pub instance: &'a Instance,
    pub defaults: &'a LaunchDefaults,
    pub credentials: &'a Credentials,
    pub os: Os,
}

pub(crate) fn prepare(input: &Prepare<'_>) -> Result<LaunchSpec, InstanceError> {
    let Prepare {
        paths,
        resolved,
        installed,
        runtime,
        instance,
        defaults,
        os,
        ..
    } = *input;
    let info = &resolved.info;
    let resolution = instance.resolution.or(defaults.resolution);
    let environment = Environment {
        os,
        arch: runtime.arch,
        features: Features {
            has_custom_resolution: resolution.is_some(),
            ..Features::default()
        },
    };

    let game_dir = paths.instance(instance.id);
    let natives_dir = paths.natives_dir(&resolved.id);
    let game_assets = game_assets(paths, installed, &game_dir);
    let classpath = classpath(
        &info.libraries,
        &paths.libraries,
        &environment,
        paths.version_file(&resolved.id, "jar"),
    )?;
    let separator = if os == Os::Windows { ";" } else { ":" };

    let placeholders = placeholders(
        input,
        &Locations {
            game_dir: &game_dir,
            game_assets: &game_assets,
            natives_dir: &natives_dir,
            classpath: &classpath,
            separator,
        },
        resolution,
    );

    let memory_max = instance.memory_max.unwrap_or(defaults.memory_max);
    let user_args = instance.jvm_args.as_ref().unwrap_or(&defaults.jvm_args);
    let jvm_args = jvm::arguments(
        info,
        &environment,
        &placeholders,
        &JvmOptions {
            memory_max,
            log_config: installed.log_config.as_deref(),
            user: user_args,
        },
    );
    let game_args = game_arguments(input, &environment, &placeholders);

    let java_home = runtime
        .executable
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    let mut read_only = vec![
        paths.libraries.clone(),
        paths.assets.clone(),
        paths.versions.clone(),
        natives_dir.clone(),
    ];
    read_only.extend(java_home.clone());

    Ok(LaunchSpec {
        java: runtime.executable.clone(),
        java_home,
        main_class: info.main_class.clone(),
        classpath,
        natives_dir,
        assets_root: paths.assets.clone(),
        game_assets,
        game_dir: game_dir.clone(),
        log_config: installed.log_config.clone(),
        memory_max,
        jvm_args,
        game_args,
        env: Vec::new(),
        read_only,
        read_write: vec![game_dir],
    })
}

struct Locations<'a> {
    game_dir: &'a Path,
    game_assets: &'a Path,
    natives_dir: &'a Path,
    classpath: &'a [PathBuf],
    separator: &'static str,
}

fn placeholders(
    input: &Prepare<'_>,
    locations: &Locations<'_>,
    resolution: Option<Resolution>,
) -> Placeholders {
    let Prepare {
        paths,
        resolved,
        installed,
        credentials,
        ..
    } = *input;
    let info = &resolved.info;
    let mut placeholders = Placeholders::new();
    placeholders.set("auth_player_name", &credentials.name);
    placeholders.set("auth_uuid", credentials.uuid.simple().to_string());
    placeholders.set("auth_access_token", ACCESS_TOKEN);
    placeholders.set("auth_session", SESSION);
    placeholders.set("auth_xuid", XUID);
    placeholders.set("clientid", CLIENT_ID);
    placeholders.set("user_type", USER_TYPE);
    placeholders.set("user_properties", "{}");
    placeholders.set("version_name", &resolved.id);
    placeholders.set("version_type", &info.kind);
    placeholders.set("game_directory", display(locations.game_dir));
    placeholders.set("assets_root", display(&paths.assets));
    placeholders.set("game_assets", display(locations.game_assets));
    placeholders.set("assets_index_name", &installed.index_id);
    placeholders.set("natives_directory", display(locations.natives_dir));
    placeholders.set("library_directory", display(&paths.libraries));
    placeholders.set("launcher_name", LAUNCHER_NAME);
    placeholders.set("launcher_version", env!("CARGO_PKG_VERSION"));
    placeholders.set("classpath_separator", locations.separator);
    placeholders.set(
        "classpath",
        locations
            .classpath
            .iter()
            .map(|path| display(path))
            .collect::<Vec<_>>()
            .join(locations.separator),
    );
    if let Some(resolution) = resolution {
        placeholders.set("resolution_width", resolution.width.to_string());
        placeholders.set("resolution_height", resolution.height.to_string());
    }
    placeholders
}

fn game_arguments(
    input: &Prepare<'_>,
    environment: &Environment,
    placeholders: &Placeholders,
) -> Vec<String> {
    let info = &input.resolved.info;
    let mut arguments = info
        .minecraft_arguments
        .as_deref()
        .map(|legacy| legacy::game_arguments(legacy, placeholders))
        .unwrap_or_default();
    if let Some(modern) = info.arguments.as_ref() {
        arguments.extend(render(&modern.game, environment, placeholders));
    }
    if info.minecraft_arguments.is_some() && environment.features.has_custom_resolution {
        arguments.extend(
            [
                "--width",
                "${resolution_width}",
                "--height",
                "${resolution_height}",
            ]
            .iter()
            .map(|argument| placeholders.substitute(argument)),
        );
    }
    arguments
}

fn game_assets(paths: &InstancePaths, installed: &InstalledVersion, game_dir: &Path) -> PathBuf {
    if installed.index.is_virtual {
        paths.virtual_assets().join(&installed.index_id)
    } else if installed.index.map_to_resources {
        game_dir.join("resources")
    } else {
        paths.assets.clone()
    }
}

fn display(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
