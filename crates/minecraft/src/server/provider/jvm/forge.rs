use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use common::download::{Checksum, Job};

use super::host::{MODS, exists, profile, text};
use super::{Installer, JvmHost, Program, Startup};
use crate::content::compatible;
use crate::core::fs;
use crate::game::{Coordinate, Library};
use crate::loader::{GameVersion, LoaderKind};
use crate::server::provider::{
    JavaVersions, Launch, Recognised, ServerProvider, Setup, SoftwareProfile, SoftwareVersion,
};
use crate::server::{Sample, ServerError, Stage};

const ARTIFACTS: [&str; 2] = ["forge", "neoforge"];
const INSTALLER: &str = "installer";
const INSTALL: &str = "--installServer";
const INSTALLED_FILE: &str = ".hestia-installed";
const LIBRARIES_DIR: &str = "libraries";

pub(super) struct Forge {
    kind: LoaderKind,
    profile: SoftwareProfile,
    startup: Startup,
    group: &'static str,
    maven_url: &'static str,
    host: Arc<JvmHost>,
}

impl Forge {
    pub(super) fn new(
        kind: LoaderKind,
        name: &'static str,
        group: &'static str,
        maven_url: &'static str,
        host: Arc<JvmHost>,
    ) -> Self {
        Self {
            kind,
            profile: profile(kind.into(), name, MODS, compatible(kind)),
            startup: Startup::exact(&format!(
                r"\b{name} mod loading, version (?<version>[^,]+), for MC (?<game>\S+)"
            )),
            group,
            maven_url,
            host,
        }
    }

    async fn libraries(&self, game: &str, version: &str) -> Result<Vec<Library>, ServerError> {
        let loaders = &self.host.toolkit.loaders;
        Ok(loaders.libraries(self.kind, game, version).await?)
    }

    fn coordinate<'a>(
        &self,
        libraries: &'a [Library],
        game: &str,
    ) -> Result<Coordinate<'a>, ServerError> {
        libraries
            .iter()
            .filter_map(|library| Coordinate::parse(&library.name))
            .find(|it| it.group == self.group && ARTIFACTS.contains(&it.artifact))
            .ok_or_else(|| ServerError::no_server(self.kind, game))
    }

    async fn fetch_installer(
        &self,
        setup: &Setup<'_>,
        game: &str,
        coordinate: &Coordinate<'_>,
    ) -> Result<PathBuf, ServerError> {
        let url = format!(
            "{}/{}",
            self.maven_url,
            Coordinate {
                extension: "jar",
                ..*coordinate
            }
            .path_with(Some(INSTALLER))
        );
        let version = coordinate.version;
        let sha1 = self
            .host
            .cache
            .bytes(
                &format!("{url}.sha1"),
                &format!("{}/{version}.sha1", self.kind),
            )
            .await?;
        let jar = self.host.build_jar(self.kind.into(), game, version);
        let job = Job::new(url, &jar).checksum(Checksum::Sha1(
            String::from_utf8_lossy(&sha1).trim().to_owned(),
        ));
        self.host.fetch(setup, job).await?;
        Ok(jar)
    }
}

#[async_trait]
impl ServerProvider for Forge {
    fn profile(&self) -> &SoftwareProfile {
        &self.profile
    }

    fn recognise(&self, sample: &Sample) -> Option<Recognised> {
        self.startup.recognise(sample)
    }

    async fn game_versions(&self) -> Result<Vec<GameVersion>, ServerError> {
        self.host.game_versions(self.kind).await
    }

    async fn default_properties(
        &self,
        game: &str,
    ) -> Result<Vec<(&'static str, &'static str)>, ServerError> {
        self.host.default_properties(game).await
    }

    async fn java_versions(&self, game: &str) -> Result<Option<JavaVersions>, ServerError> {
        self.host.java_versions(game).await.map(Some)
    }

    async fn versions(&self, game: &str) -> Result<Vec<SoftwareVersion>, ServerError> {
        let versions = self.host.loader_versions(self.kind, game).await?;
        if let Some(newest) = versions.first() {
            self.coordinate(&self.libraries(game, &newest.id).await?, game)?;
        }
        Ok(versions)
    }

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError> {
        let host = &self.host;
        let version = setup.required_version(self.profile.id)?;
        let game = host.game(setup.game_version).await?;
        let libraries = self.libraries(&game.game, version).await?;
        let coordinate = self.coordinate(&libraries, &game.game)?;
        let runtime = host.runtime(&game, setup).await?;

        let marker = setup.dir.join(INSTALLED_FILE);
        let installed = tokio::fs::read_to_string(&marker).await.unwrap_or_default();
        let current = entry(setup.dir, &coordinate).await;
        let entry = match current.filter(|_| installed == coordinate.version) {
            Some(entry) => entry,
            None => {
                let installer = Installer {
                    jar: self.fetch_installer(setup, &game.game, &coordinate).await?,
                    args: vec![INSTALL.to_owned()],
                    dir: setup.dir.to_path_buf(),
                    env: Vec::new(),
                };
                (setup.note)(format!(
                    "Installing {} {}, this can take a few minutes",
                    self.kind, coordinate.version
                ));
                (setup.on_stage)(Stage::Processing);
                host.run_installer(&runtime, installer, setup).await?;
                fs::write_atomic(&marker, coordinate.version.as_bytes())
                    .await
                    .map_err(ServerError::io(&marker))?;
                entry(setup.dir, &coordinate)
                    .await
                    .ok_or(ServerError::InstallFailed)?
            }
        };

        let program = Program {
            entry,
            read_only: Vec::new(),
        };
        host.launch(setup, &game, &runtime, program).await
    }
}

async fn entry(dir: &Path, coordinate: &Coordinate<'_>) -> Option<Vec<String>> {
    let Coordinate {
        artifact, version, ..
    } = coordinate;
    let args = dir
        .join(LIBRARIES_DIR)
        .join(coordinate.path())
        .with_file_name(if cfg!(windows) {
            "win_args.txt"
        } else {
            "unix_args.txt"
        });
    if exists(&args).await {
        return Some(vec![format!("@{}", args.display())]);
    }
    for name in [
        format!("{artifact}-{version}.jar"),
        format!("{artifact}-{version}-universal.jar"),
    ] {
        let jar = dir.join(name);
        if exists(&jar).await {
            return Some(vec!["-jar".to_owned(), text(&jar)]);
        }
    }
    None
}
