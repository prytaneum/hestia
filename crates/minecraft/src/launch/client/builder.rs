use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{
    ACCESS_TOKEN, Credentials, JvmOptions, Placeholders, QuickPlayTarget, SESSION, classpath,
    jvm_arguments, legacy_game_arguments, render,
};
use crate::auth::CLIENT_ID;
use crate::core::host::Os;
use crate::game::{Environment, Features, GameError, GamePaths, InstalledVersion, ResolvedVersion};
use crate::java::Runtime;
use crate::process::{Entry, LaunchSpec};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

pub(crate) struct LaunchSettings {
    pub memory_max: u32,
    pub jvm_args: Vec<String>,
    pub resolution: Option<Resolution>,
}

const LAUNCHER_NAME: &str = "hestia";
const USER_TYPE: &str = "msa";
const XUID: &str = "0";
const QUICK_PLAY_HOST: &str = "hestia.quickPlay.host";
const QUICK_PLAY_PORT: &str = "hestia.quickPlay.port";

pub(crate) struct Prepare<'a> {
    pub paths: &'a GamePaths,
    pub game_dir: &'a Path,
    pub resolved: &'a ResolvedVersion,
    pub installed: &'a InstalledVersion,
    pub runtime: &'a Runtime,
    pub settings: &'a LaunchSettings,
    pub credentials: &'a Credentials,
    pub quick_play: Option<&'a QuickPlayTarget>,
    pub os: Os,
}

pub(crate) fn prepare(input: &Prepare<'_>) -> Result<LaunchSpec, GameError> {
    let Prepare {
        paths,
        game_dir,
        resolved,
        installed,
        runtime,
        settings,
        quick_play,
        os,
        ..
    } = *input;
    let info = &resolved.info;
    let environment = Environment {
        os,
        arch: runtime.arch,
        features: Features {
            has_custom_resolution: settings.resolution.is_some(),
            is_quick_play_singleplayer: matches!(quick_play, Some(QuickPlayTarget::World(_))),
            is_quick_play_multiplayer: matches!(quick_play, Some(QuickPlayTarget::Server(_))),
            ..Features::default()
        },
    };

    let natives_dir = paths.natives_dir(&resolved.id);
    let game_assets = game_assets(paths, installed, game_dir);
    let classpath = classpath(
        &info.libraries,
        &paths.libraries,
        &environment,
        paths.version_file(&resolved.id, "jar"),
    )?;
    let separator = os.classpath_separator();

    let placeholders = placeholders(
        input,
        &Locations {
            game_dir,
            game_assets: &game_assets,
            natives_dir: &natives_dir,
            classpath: &classpath,
            separator,
        },
    );

    let memory_max = settings.memory_max;
    let mut jvm_args = jvm_arguments(
        info,
        &environment,
        &placeholders,
        &JvmOptions {
            memory_max,
            log_config: installed.log_config.as_deref(),
            user: &settings.jvm_args,
        },
    );
    let game_args = game_arguments(input, &environment, &placeholders);

    let java_home = runtime.home();
    let mut read_only = vec![
        paths.libraries.clone(),
        paths.assets.clone(),
        paths.versions.clone(),
        natives_dir,
    ];
    read_only.extend(java_home.clone());
    if let Some(QuickPlayTarget::InjectedServer { host, port, agent }) = quick_play {
        jvm_args.extend([
            format!("-javaagent:{}", display(agent)),
            format!("-D{QUICK_PLAY_HOST}={host}"),
            format!("-D{QUICK_PLAY_PORT}={port}"),
        ]);
        read_only.extend(agent.parent().map(Path::to_path_buf));
    }

    Ok(LaunchSpec {
        java: runtime.executable.clone(),
        java_home,
        entry: Entry::Class(info.main_class.clone()),
        game_dir: game_dir.to_path_buf(),
        memory_max,
        jvm_args,
        game_args,
        env: Vec::new(),
        read_only,
        read_write: vec![game_dir.to_path_buf()],
        console: false,
    })
}

struct Locations<'a> {
    game_dir: &'a Path,
    game_assets: &'a Path,
    natives_dir: &'a Path,
    classpath: &'a [PathBuf],
    separator: &'static str,
}

fn placeholders(input: &Prepare<'_>, locations: &Locations<'_>) -> Placeholders {
    let Prepare {
        paths,
        resolved,
        installed,
        settings,
        credentials,
        quick_play,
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
    if let Some(resolution) = settings.resolution {
        placeholders.set("resolution_width", resolution.width.to_string());
        placeholders.set("resolution_height", resolution.height.to_string());
    }
    match quick_play {
        Some(QuickPlayTarget::World(world)) => placeholders.set("quickPlaySingleplayer", world),
        Some(QuickPlayTarget::Server(address)) => {
            placeholders.set("quickPlayMultiplayer", address);
        }
        Some(QuickPlayTarget::LegacyServer { .. } | QuickPlayTarget::InjectedServer { .. })
        | None => {}
    }
    placeholders
}

fn game_arguments(
    input: &Prepare<'_>,
    environment: &Environment,
    placeholders: &Placeholders,
) -> Vec<String> {
    let info = &input.resolved.info;
    let modern = info
        .arguments
        .as_ref()
        .filter(|arguments| !arguments.game.is_empty());
    let mut arguments = match (modern, info.minecraft_arguments.as_deref()) {
        (Some(modern), _) => render(&modern.game, environment, placeholders),
        (None, Some(legacy)) => legacy_game_arguments(legacy, placeholders),
        (None, None) => Vec::new(),
    };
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
    if let Some(QuickPlayTarget::LegacyServer { host, port }) = input.quick_play {
        arguments.extend([
            "--server".to_owned(),
            host.clone(),
            "--port".to_owned(),
            port.to_string(),
        ]);
    }
    arguments
}

fn game_assets(paths: &GamePaths, installed: &InstalledVersion, game_dir: &Path) -> PathBuf {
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
