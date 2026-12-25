use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::download::{Checksum, Job};

use super::{EVIDENCE, JvmToolkit, dialect};
use crate::content::ContentKind;
use crate::core::cache::Cache;
use crate::core::fs;
use crate::core::host::Host;
use crate::core::properties::Properties;
use crate::game::{ResolvedVersion, Side};
use crate::java::{JavaError, Requirement, Runtime, Vendor, bundle};
use crate::loader::{GameVersion, LoaderKind};
use crate::process::LaunchSpec;
use crate::server::ports::{PortSpec, Ports, is_free};
use crate::server::properties::{FILE, PORT_KEY, PropertiesFiles};
use crate::server::provider::{
    Commands, IconFile, JavaVersions, Launch, LogLayout, PlayerLines, Setup, SoftwareProfile,
    SoftwareVersion, WorldLayout,
};
use crate::server::{ServerError, Stage};

const CACHE: &str = "servers";
pub(in crate::server) const EULA_FILE: &str = "eula.txt";
const EULA_ACCEPTED: &[u8] = b"eula=true\n";
const SAVED: [&str; 3] = [
    "Saved the game",
    "Saved the world",
    "CONSOLE: Save complete",
];
const ENCODING: [&str; 3] = [
    "-Dfile.encoding=UTF-8",
    "-Dstdout.encoding=UTF-8",
    "-Dstderr.encoding=UTF-8",
];
const AGENT_MODE: &str = "server";
const READY: [&str; 2] = ["Done (", "! For help, type "];
const STOP: &str = "stop";
const JOINED: &str =
    r"^(?:\[[^\]]*\] ?)+: (?<name>[^\s\[\]:]+)\[.*?\] logged in with entity id \d+ at ";
const LEFT: &str = r"^(?:\[[^\]]*\] ?)+: (?<name>[^\s\[\]:]+) lost connection: ";
const NO_GUI: &str = "nogui";
const ADDRESS_KEY: &str = "server-ip";
const GAME_PORT: &str = "game";
const PLUGINS: &[ContentKind] = &[ContentKind::Plugin, ContentKind::DataPack];
pub(super) const MODS: &[ContentKind] = &[ContentKind::Mod, ContentKind::DataPack];
const COMMANDS: Commands = Commands {
    announce: "say",
    pause_saving: "save-off",
    save: "save-all flush",
    is_saved,
    resume_saving: "save-on",
    namespace: "",
    is_whitelist,
};
const BUKKIT_COMMANDS: Commands = Commands {
    namespace: "minecraft:",
    ..COMMANDS
};
const LOGS: LogLayout = LogLayout {
    logs: "logs",
    current: "latest.log",
    log_name: r"^(?<date>\d{4}-\d{2}-\d{2})-\d+\.log(?:\.gz)?$",
    time: r"^\[(?:\S+ )?(?<time>\d{2}:\d{2}:\d{2})",
    entry: concat!(
        r"^\W{0,4}(?:(?:\[[^\]]*\]\s?)+:\s?",
        r"|(?:[\d:.-]+ ){0,2}\[(?:[^\]]*\W)?(?:FINE|INFO|WARNING|SEVERE|DEBUG|WARN|ERROR|FATAL)\]\s?)",
    ),
    level: r"\b(?:(?<warn>WARN(?:ING)?)|(?<error>ERROR|FATAL|SEVERE))\s*\]",
    reports: "crash-reports",
    report_name: r"^crash-(?<date>\d{4}-\d{2}-\d{2})_(?<time>\d{2}\.\d{2}\.\d{2}).*\.txt$",
    cause: r"(?m)^Description: (?<cause>.+?)\s*$",
    trace: r"^\s+at |^\s*\.{3} \d+ more|^Caused by: |^[\w$.]+(?:Exception|Error)\b|^Description: ",
};
const ICON: IconFile = IconFile {
    name: "server-icon.png",
    size: 64,
};
const PORTS: &[PortSpec] = &[
    PortSpec {
        name: GAME_PORT,
        keys: &[PORT_KEY, "query.port"],
        default: 25565,
    },
    PortSpec {
        name: "rcon",
        keys: &["rcon.port"],
        default: 25575,
    },
    PortSpec {
        name: "management",
        keys: &["management-server-port"],
        default: 25585,
    },
];

pub(super) struct JvmHost {
    pub(super) toolkit: JvmToolkit,
    pub(super) cache: Cache,
    properties: Arc<PropertiesFiles>,
}

pub(super) struct Program {
    pub entry: Vec<String>,
    pub read_only: Vec<PathBuf>,
}

impl JvmHost {
    pub(super) fn new(toolkit: JvmToolkit, properties: Arc<PropertiesFiles>) -> Self {
        Self {
            cache: Cache::new(toolkit.paths.cache.join(CACHE), toolkit.http.clone()),
            toolkit,
            properties,
        }
    }

    pub(super) async fn game(&self, version: &str) -> Result<ResolvedVersion, ServerError> {
        Ok(self
            .toolkit
            .loaders
            .resolve(version, LoaderKind::Vanilla, None)
            .await?)
    }

    pub(super) async fn game_versions(
        &self,
        kind: LoaderKind,
    ) -> Result<Vec<GameVersion>, ServerError> {
        Ok(self.toolkit.loaders.game_versions(kind).await?)
    }

    pub(super) async fn supported(
        &self,
        games: &HashSet<String>,
    ) -> Result<Vec<GameVersion>, ServerError> {
        let mut versions = self.game_versions(LoaderKind::Vanilla).await?;
        versions.retain(|version| games.contains(&version.id));
        Ok(versions)
    }

    pub(super) async fn default_properties(
        &self,
        game: &str,
    ) -> Result<Vec<(&'static str, &'static str)>, ServerError> {
        let released = self.toolkit.loaders.released(game).await?;
        Ok(dialect::defaults(released))
    }

    pub(super) async fn java_versions(&self, game: &str) -> Result<JavaVersions, ServerError> {
        let required = self.game(game).await?.info.java_requirement().major;
        let mut available = self.toolkit.java.majors().await.unwrap_or_else(|error| {
            tracing::warn!(%error, "java versions unavailable");
            Vec::new()
        });
        available.push(required);
        available.sort_unstable_by(|a, b| b.cmp(a));
        available.dedup();
        Ok(JavaVersions {
            required,
            available,
        })
    }

    pub(super) async fn loader_versions(
        &self,
        kind: LoaderKind,
        game: &str,
    ) -> Result<Vec<SoftwareVersion>, ServerError> {
        self.game(game).await?;
        let versions = self.toolkit.loaders.versions(kind, game).await?;
        if versions.is_empty() {
            return Err(ServerError::no_server(kind, game));
        }
        Ok(versions)
    }

    pub(super) async fn runtime(
        &self,
        game: &ResolvedVersion,
        setup: &Setup<'_>,
    ) -> Result<Runtime, ServerError> {
        let requirement = setup.java.map_or_else(
            || game.info.java_requirement(),
            |major| Requirement {
                component: None,
                major,
            },
        );
        let host = Host::current().ok_or(JavaError::UnsupportedPlatform)?;
        let mut installing = false;
        Ok(self
            .toolkit
            .java
            .ensure(&requirement, host.arch, Vendor::default(), |progress| {
                if !installing {
                    installing = true;
                    (setup.note)(format!("Installing Java {}", requirement.major));
                }
                (setup.on_stage)(Stage::Java(progress));
            })
            .await?)
    }

    pub(super) async fn fetch(&self, setup: &Setup<'_>, job: Job) -> Result<(), ServerError> {
        let downloader = &self.toolkit.downloader;
        Ok(downloader
            .run(vec![job], |progress| setup.downloading(progress))
            .await?)
    }

    pub(super) async fn game_jar(
        &self,
        setup: &Setup<'_>,
        game: &ResolvedVersion,
    ) -> Result<PathBuf, ServerError> {
        let download = game
            .info
            .download(Side::Server)
            .ok_or_else(|| ServerError::no_server(LoaderKind::Vanilla, &game.game))?;
        let jar = self.toolkit.paths.game_jar(&game.game, Side::Server);
        let job = Job::new(&download.url, &jar)
            .size(download.size)
            .checksum(Checksum::Sha1(download.sha1.clone()));
        self.fetch(setup, job).await?;
        Ok(jar)
    }

    pub(super) fn build_jar(&self, software: &str, game: &str, build: &str) -> PathBuf {
        self.toolkit
            .paths
            .version_dir(&format!("{game}-{software}-{build}"))
            .join(format!("{software}-{game}-{build}.jar"))
    }

    pub(super) async fn launch_jar(
        &self,
        setup: &Setup<'_>,
        download: Job,
    ) -> Result<Launch, ServerError> {
        let jar = download.dest.clone();
        self.fetch(setup, download).await?;
        let game = self.game(setup.game_version).await?;
        let runtime = self.runtime(&game, setup).await?;
        let program = Program {
            entry: vec!["-jar".to_owned(), text(&jar)],
            read_only: jar.parent().map(Path::to_path_buf).into_iter().collect(),
        };
        self.launch(setup, &game, &runtime, program).await
    }

    pub(super) async fn launch(
        &self,
        setup: &Setup<'_>,
        game: &ResolvedVersion,
        runtime: &Runtime,
        program: Program,
    ) -> Result<Launch, ServerError> {
        self.configure(setup, game).await?;
        let bundle_dir = self.toolkit.paths.bundle_dir();
        let agent = bundle::install(&bundle_dir)
            .await
            .map_err(ServerError::io(&bundle_dir))?;
        let args = [
            format!("-javaagent:{}={AGENT_MODE}", agent.display()),
            format!("-Xmx{}M", setup.memory_max),
        ]
        .into_iter()
        .chain(ENCODING.map(str::to_owned))
        .chain(setup.jvm_args.iter().cloned())
        .chain(program.entry)
        .chain([NO_GUI.to_owned()])
        .collect();
        Ok(Launch {
            spec: LaunchSpec {
                program: runtime.executable.clone(),
                args,
                dir: setup.dir.to_path_buf(),
                memory_max: setup.memory_max,
                env: Vec::new(),
                read_only: program
                    .read_only
                    .into_iter()
                    .chain([bundle_dir])
                    .chain(runtime.home())
                    .collect(),
                read_write: vec![setup.dir.to_path_buf()],
                console: true,
            },
            ready: READY.map(str::to_owned).to_vec(),
            stop: STOP.to_owned(),
            completes: true,
            players: Some(PlayerLines {
                joined: JOINED.to_owned(),
                left: LEFT.to_owned(),
            }),
        })
    }

    async fn configure(
        &self,
        setup: &Setup<'_>,
        game: &ResolvedVersion,
    ) -> Result<(), ServerError> {
        let eula = setup.dir.join(EULA_FILE);
        if !exists(&eula).await {
            fs::write_atomic(&eula, EULA_ACCEPTED)
                .await
                .map_err(ServerError::io(&eula))?;
        }
        let released = game.info.release_time;
        let properties = self
            .properties
            .edit(setup.dir, |properties| {
                let assigned = assign_ports(properties, setup.ports);
                let adapted = released.is_some_and(|released| dialect::adapt(properties, released));
                assigned || adapted
            })
            .await?;
        if let Some(released) = released {
            for key in dialect::ignored(&properties, released) {
                (setup.note)(format!(
                    "{key}=false has no effect on this version, set the game rule instead"
                ));
            }
        }
        check_port(&properties, setup.ports)
    }
}

pub(super) const fn profile(
    id: &'static str,
    name: &'static str,
    kinds: &'static [ContentKind],
    loaders: &'static [&'static str],
) -> SoftwareProfile {
    SoftwareProfile {
        id,
        name,
        kinds,
        loaders,
        root_file: FILE,
        evidence: EVIDENCE,
        worlds: WorldLayout::Vanilla,
        ports: PORTS,
        commands: COMMANDS,
        logs: LOGS,
        icon: Some(ICON),
    }
}

pub(super) const fn bukkit_profile(
    id: &'static str,
    name: &'static str,
    loaders: &'static [&'static str],
) -> SoftwareProfile {
    SoftwareProfile {
        worlds: WorldLayout::Bukkit,
        commands: BUKKIT_COMMANDS,
        ..profile(id, name, PLUGINS, loaders)
    }
}

pub(super) fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

pub(super) async fn exists(path: &Path) -> bool {
    tokio::fs::try_exists(path).await.unwrap_or(false)
}

fn is_saved(line: &str) -> bool {
    SAVED.iter().any(|saved| message(line).starts_with(saved))
}

fn is_whitelist(line: &str, enabled: bool) -> bool {
    let state = if enabled { "on" } else { "off" };
    [
        format!("Whitelist is now turned {state}"),
        format!("Whitelist is already turned {state}"),
        format!("Turned {state} the whitelist"),
    ]
    .iter()
    .any(|answer| message(line).starts_with(answer))
}

fn message(line: &str) -> &str {
    line.split_once("]: ")
        .or_else(|| line.split_once("[INFO] "))
        .map_or(line, |(_, message)| message)
}

fn assign_ports(properties: &mut Properties, ports: &Ports) -> bool {
    let mut changed = false;
    for spec in PORTS {
        let Some(port) = ports.get(spec.name).map(u16::to_string) else {
            continue;
        };
        for key in spec.keys {
            if properties.get(key).as_ref() != Some(&port) {
                properties.set(key, &port);
                changed = true;
            }
        }
    }
    changed
}

fn check_port(properties: &Properties, ports: &Ports) -> Result<(), ServerError> {
    let address = properties
        .get(ADDRESS_KEY)
        .and_then(|address| address.trim().parse().ok())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    match ports.get(GAME_PORT) {
        Some(port) if !is_free(address, *port) => Err(ServerError::PortInUse(*port)),
        _ => Ok(()),
    }
}
