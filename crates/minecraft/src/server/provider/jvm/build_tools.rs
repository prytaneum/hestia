use std::collections::HashSet;
use std::env;
use std::io;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use common::download::Job;
use serde::Deserialize;
use tokio::sync::{Mutex, Notify};

use super::host::{exists, text};
use super::{Installer, JvmHost};
use crate::core::cache::FetchError;
use crate::core::fs;
use crate::java::{JavaError, Runtime};
use crate::server::provider::Setup;
use crate::server::{ServerError, Stage};

const HUB: &str = "https://hub.spigotmc.org";
const TOOLS: &str = "jenkins/job/BuildTools/lastSuccessfulBuild/artifact/target/BuildTools.jar";
const LISTING_TTL: Duration = Duration::from_secs(10 * 60);
const DIR: &str = "spigot";
const CLASS_FILE_OFFSET: u32 = 44;
const OLDEST_JAVA: u32 = 8;
const GIT: &str = "git";

pub(super) struct BuildTools {
    pub(super) host: Arc<JvmHost>,
    root: PathBuf,
    building: Mutex<()>,
    built: Notify,
}

#[derive(Deserialize)]
pub(super) struct Revision {
    pub name: String,
    #[serde(default, rename = "javaVersions")]
    class_files: Option<(u32, u32)>,
}

impl BuildTools {
    pub(super) fn new(host: Arc<JvmHost>) -> Self {
        Self {
            root: host.toolkit.paths.cache.join(DIR),
            host,
            building: Mutex::default(),
            built: Notify::new(),
        }
    }

    pub(super) async fn revisions(&self) -> Result<HashSet<String>, ServerError> {
        let listing = self
            .host
            .cache
            .text(
                &format!("{HUB}/versions/"),
                &format!("{DIR}/versions.html"),
                Some(LISTING_TTL),
            )
            .await?;
        Ok(listing
            .split("href=\"")
            .filter_map(|link| link.split_once(".json\""))
            .map(|(name, _)| name.to_owned())
            .collect())
    }

    pub(super) async fn revision(&self, name: &str) -> Result<Option<Revision>, ServerError> {
        let revision = self
            .host
            .cache
            .json(
                &format!("{HUB}/versions/{name}.json"),
                &format!("{DIR}/{name}.json"),
                Some(LISTING_TTL),
            )
            .await;
        match revision {
            Err(FetchError::Service { status: 404, .. }) => Ok(None),
            revision => Ok(Some(revision?)),
        }
    }

    pub(super) async fn ensure(
        &self,
        setup: &Setup<'_>,
        software: &'static str,
        id: &str,
    ) -> Result<PathBuf, ServerError> {
        let jar = self.host.build_jar(software, setup.game_version, id);
        if exists(&jar).await {
            return Ok(jar);
        }
        (setup.on_stage)(Stage::Processing);
        let _building = match self.building.try_lock() {
            Ok(building) => building,
            Err(_) => {
                (setup.note)("Waiting for another build to finish".to_owned());
                let mut turn = pin!(self.building.lock());
                loop {
                    tokio::select! {
                        building = &mut turn => break building,
                        () = self.built.notified() => {
                            if exists(&jar).await {
                                return Ok(jar);
                            }
                        }
                    }
                }
            }
        };
        if !exists(&jar).await {
            self.build(setup, software, id, &jar).await?;
            self.built.notify_waiters();
        }
        Ok(jar)
    }

    async fn build(
        &self,
        setup: &Setup<'_>,
        software: &'static str,
        id: &str,
        jar: &Path,
    ) -> Result<(), ServerError> {
        if !cfg!(windows) && !is_installed(GIT) {
            return Err(ServerError::GitRequired);
        }
        let game = setup.game_version;
        let (name, revision) = match self.revision(id).await? {
            Some(revision) => (id, revision),
            None => (
                game,
                self.revision(game)
                    .await?
                    .ok_or_else(|| ServerError::no_server(software, game))?,
            ),
        };
        let jdk = self.jdk(setup, &revision).await?;
        let tools = self.root.join("tools").join("BuildTools.jar");
        self.host
            .fetch(setup, Job::new(format!("{HUB}/{TOOLS}"), &tools))
            .await?;

        let (work, home) = (self.root.join("work"), self.root.join("home"));
        let unfinished = self.root.join("unfinished");
        if exists(&unfinished).await {
            fs::discard(&work).await;
        }
        for dir in [&work, &home] {
            tokio::fs::create_dir_all(dir)
                .await
                .map_err(ServerError::io(dir))?;
        }
        fs::write_atomic(&unfinished, name.as_bytes())
            .await
            .map_err(ServerError::io(&unfinished))?;

        (setup.note)(format!(
            "Building {software} {id} on this computer, this can take several minutes"
        ));
        (setup.on_stage)(Stage::Processing);
        let output = work.join("output");
        fs::discard(&output).await;
        let installer = Installer {
            jar: tools,
            args: [
                "--nogui",
                "--rev",
                name,
                "--compile",
                &software.to_ascii_uppercase(),
                "--output-dir",
                &text(&output),
            ]
            .map(str::to_owned)
            .to_vec(),
            dir: work,
            env: isolated(&home),
        };
        self.host.run_installer(&jdk, installer, setup).await?;
        let built = built_jar(&output, software)
            .await
            .map_err(ServerError::io(&output))?
            .ok_or(ServerError::InstallFailed)?;
        if let Some(parent) = jar.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(ServerError::io(parent))?;
        }
        fs::rename(&built, jar)
            .await
            .map_err(ServerError::io(&built))?;
        tokio::fs::remove_file(&unfinished)
            .await
            .map_err(ServerError::io(&unfinished))
    }

    async fn jdk(&self, setup: &Setup<'_>, revision: &Revision) -> Result<Runtime, ServerError> {
        let java = &self.host.toolkit.java;
        let (oldest, newest) =
            revision
                .class_files
                .map_or((OLDEST_JAVA, OLDEST_JAVA), |(oldest, newest)| {
                    (
                        oldest.saturating_sub(CLASS_FILE_OFFSET),
                        newest.saturating_sub(CLASS_FILE_OFFSET),
                    )
                });
        let major = java
            .majors()
            .await?
            .into_iter()
            .filter(|major| (oldest..=newest).contains(major))
            .min()
            .ok_or(JavaError::NotAvailable { major: oldest })?;
        let mut installing = false;
        Ok(java
            .jdk(major, |progress| {
                if !installing {
                    installing = true;
                    (setup.note)(format!("Installing JDK {major}"));
                }
                (setup.on_stage)(Stage::Java(progress));
            })
            .await?)
    }
}

async fn built_jar(output: &Path, software: &str) -> io::Result<Option<PathBuf>> {
    let mut files = tokio::fs::read_dir(output).await?;
    while let Some(file) = files.next_entry().await? {
        let name = file.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(software) && name.ends_with(".jar") {
            return Ok(Some(file.path()));
        }
    }
    Ok(None)
}

fn isolated(home: &Path) -> Vec<(String, String)> {
    let git = home.join(".gitconfig");
    [
        ("HOME", text(home)),
        ("GIT_CONFIG_GLOBAL", text(&git)),
        (
            "JAVA_TOOL_OPTIONS",
            format!("-Duser.home=\"{}\"", home.display()),
        ),
    ]
    .map(|(key, value)| (key.to_owned(), value))
    .to_vec()
}

fn is_installed(program: &str) -> bool {
    env::var_os("PATH")
        .is_some_and(|path| env::split_paths(&path).any(|dir| dir.join(program).is_file()))
}
