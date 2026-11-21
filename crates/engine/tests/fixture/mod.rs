//! Stand-in flavors and content sources. The provider traits are the engine's
//! real seams; these are the second adapter behind them, so a flow can be
//! driven without reaching Mojang, Modrinth or a JDK mirror.

pub mod pack;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use anyhow::{bail, Result};
use async_trait::async_trait;
use engine::{
    AssetIndex, Content, ContentProvider, FlavorInfo, FlavorProvider, Hosts, InstanceProfile,
    LatestQuery, LocalFile, Minecraft, Policy, ServerJar, ServerLaunch, ServerProfile,
    ServerRuntime, Side, UrlRef,
};
use proto::content::{
    ContentKind, ContentProject, ContentVersion, SearchQuery, SearchResult, VersionQuery,
};

use proto::minecraft::{Artifact, Edition, GameVersion};

pub fn loopback() -> Arc<Policy> {
    let hosts = Hosts::new::<&str>(&[], &[])
        .expect("no hosts")
        .with_loopback(true);
    Arc::new(Policy::new(hosts))
}

/// A flavor that resolves to a profile naming `artifact`, or fails when it is
/// `None` — the two halves of what a provider can do to a create.
pub struct Flavor {
    pub info: FlavorInfo,
    pub versions: Vec<&'static str>,
    pub artifact: Option<Artifact>,
}

fn info(id: &'static str) -> FlavorInfo {
    FlavorInfo {
        id: id.into(),
        name: "Fixture".into(),
        summary: "a flavor that exists only in tests".into(),
        edition: Edition::Java,
        loads: Some(ContentKind::Mod),
        requires: std::borrow::Cow::Borrowed(&[]),
        sides: &[Side::Server, Side::Client],
        loader: None,
        compatible: std::borrow::Cow::Borrowed(&[]),
        interchange: match id == "fabric" {
            true => std::borrow::Cow::Owned(vec![
                ("mrpack".into(), "fabric-loader".into()),
                ("prism".into(), "net.fabricmc.fabric-loader".into()),
                ("replay-pack.replay".into(), "replay-fabric".into()),
            ]),
            false => std::borrow::Cow::Borrowed(&[]),
        },
    }
}

impl Flavor {
    pub fn resolving(id: &'static str) -> Flavor {
        Flavor {
            info: info(id),
            versions: vec!["1.21", "1.20.1"],
            artifact: Some(Artifact {
                url: "http://127.0.0.1:1/server.jar".into(),
                filename: "server.jar".into(),
                size: 0,
                checksum: None,
                unhashed: false,
            }),
        }
    }

    /// A flavor whose artifact is actually downloadable, for a flow that
    /// materializes it.
    pub fn serving(id: &'static str, files: &Files) -> Flavor {
        Flavor {
            info: info(id),
            versions: vec!["1.21", "1.20.1"],
            artifact: Some(Artifact {
                url: files.url("client.jar"),
                filename: "client.jar".into(),
                size: Files::BODY.len() as u64,
                checksum: None,
                unhashed: false,
            }),
        }
    }

    pub fn failing(id: &'static str) -> Flavor {
        Flavor {
            info: info(id),
            versions: vec!["1.21"],
            artifact: None,
        }
    }

    fn catalogue(&self) -> Vec<GameVersion> {
        self.versions
            .iter()
            .map(|v| GameVersion {
                id: (*v).to_string(),
                ..GameVersion::default()
            })
            .collect()
    }

    fn primary(&self) -> Result<Artifact> {
        match &self.artifact {
            Some(artifact) => Ok(artifact.clone()),
            None => bail!("this flavor cannot resolve"),
        }
    }
}

#[async_trait]
impl FlavorProvider for Flavor {
    fn info(&self) -> &FlavorInfo {
        &self.info
    }
    async fn versions(&self) -> Result<Vec<GameVersion>> {
        Ok(self.catalogue())
    }
    fn download_policy(&self, _url: &str) -> Arc<Policy> {
        loopback()
    }
    async fn resolve_server(&self, request: &engine::ResolveRequest<'_>) -> Result<ServerProfile> {
        Ok(ServerProfile {
            flavor: self.info.id.to_string(),
            game_version: request.version.clone(),
            runtime: ServerRuntime::Java {
                jar: ServerJar::Download(self.primary()?),
                launch: ServerLaunch::Jar,
                java_major: 21,
                jvm_args: Vec::new(),
            },
            ..ServerProfile::default()
        })
    }
    async fn resolve_client(
        &self,
        request: &engine::ResolveRequest<'_>,
    ) -> Result<InstanceProfile> {
        let client = self.primary()?;
        Ok(InstanceProfile {
            flavor: self.info.id.to_string(),
            game_version: request.version.clone(),
            asset_index: AssetIndex {
                id: request.version.clone(),
                artifact: Artifact {
                    url: client.url.replace("client.jar", "assets.json"),
                    filename: format!("{}.json", request.version),
                    ..Artifact::default()
                },
                total_size: 0,
            },
            client,
            java_major: 21,
            main_class: "net.minecraft.client.main.Main".into(),
            ..InstanceProfile::default()
        })
    }
}

/// A content source that serves whatever it was built with. `bulk` gives it a
/// bulk update lookup; `lookups` counts the per-project version lookups made.
#[derive(Default)]
pub struct Source {
    pub projects: Vec<ContentProject>,
    pub versions: Vec<ContentVersion>,
    pub bulk: bool,
    pub lookups: Arc<AtomicUsize>,
}

#[async_trait]
impl ContentProvider for Source {
    fn id(&self) -> &'static str {
        "fixture"
    }
    fn name(&self) -> &'static str {
        "Fixture"
    }
    fn kinds(&self) -> Vec<ContentKind> {
        vec![ContentKind::Mod, ContentKind::DataPack]
    }
    fn download_policy(&self) -> Arc<Policy> {
        loopback()
    }
    async fn search(&self, _query: &SearchQuery) -> Result<SearchResult> {
        Ok(SearchResult {
            hits: self.projects.clone(),
            total: self.projects.len() as u32,
            ..SearchResult::default()
        })
    }
    async fn project(&self, reference: &str, _kind: Option<ContentKind>) -> Result<ContentProject> {
        self.projects
            .iter()
            .find(|p| p.id == reference || p.slug == reference)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("no such project"))
    }
    async fn versions(&self, query: &VersionQuery) -> Result<Vec<ContentVersion>> {
        self.lookups.fetch_add(1, Ordering::SeqCst);
        Ok(self
            .versions
            .iter()
            .filter(|v| v.project_id == query.project)
            .cloned()
            .collect())
    }
    async fn identify(&self, files: &[LocalFile]) -> Result<HashMap<String, ContentVersion>> {
        Ok(files
            .iter()
            .filter_map(|file| {
                let name = file.path.file_name()?.to_str()?;
                let version = self
                    .versions
                    .iter()
                    .find(|v| v.files.iter().any(|f| f.artifact.filename == name))?;
                Some((file.sha1.clone(), version.clone()))
            })
            .collect())
    }
    async fn parse_url(&self, _url: &str) -> Option<UrlRef> {
        None
    }
    async fn latest(&self, query: &LatestQuery) -> Result<Option<HashMap<String, String>>> {
        if !self.bulk {
            return Ok(None);
        }
        Ok(Some(
            query
                .files
                .iter()
                .filter_map(|file| {
                    let newest = self.versions.iter().find(|v| {
                        v.project_id == file.project_id
                            && v.game_versions.contains(&query.game_version)
                    })?;
                    Some((file.project_id.clone(), newest.id.clone()))
                })
                .collect(),
        ))
    }
    async fn versions_by_id(&self, ids: &[String]) -> Result<Vec<ContentVersion>> {
        Ok(self
            .versions
            .iter()
            .filter(|v| ids.contains(&v.id))
            .cloned()
            .collect())
    }
}

/// An engine over `flavors` for both sides and `sources` for content.
pub fn engine(
    home: &std::path::Path,
    flavors: Vec<Flavor>,
    sources: Vec<Source>,
) -> engine::Engine {
    let flavors: Vec<Box<dyn FlavorProvider>> = flavors
        .into_iter()
        .map(|f| Box::new(f) as Box<dyn FlavorProvider>)
        .collect();
    let providers: Vec<Box<dyn ContentProvider>> = sources
        .into_iter()
        .map(|s| Box::new(s) as Box<dyn ContentProvider>)
        .collect();
    engine::Engine::over(
        Some(home),
        Minecraft::with_providers(flavors),
        Content::with_providers(providers),
    )
}

/// A project the fixture source catalogues.
pub fn project(id: &str, kind: ContentKind) -> ContentProject {
    ContentProject {
        id: id.to_string(),
        slug: id.to_string(),
        title: id.to_string(),
        source: "fixture".to_string(),
        kind,
        kinds: vec![kind],
        client_side: proto::content::SideSupport::Required,
        server_side: proto::content::SideSupport::Required,
        ..ContentProject::default()
    }
}

/// A downloadable version of `project`, served from `files`, optionally
/// requiring `deps`.
pub fn version(project: &str, files: &Files, game: &str, deps: &[&str]) -> ContentVersion {
    ContentVersion {
        source: "fixture".to_string(),
        id: format!("{project}-1"),
        project_id: project.to_string(),
        name: project.to_string(),
        version_number: "1.0.0".to_string(),
        game_versions: vec![game.to_string()],
        loaders: vec!["fabric".to_string()],
        files: vec![proto::content::ContentFile {
            artifact: proto::minecraft::Artifact {
                url: files.url(&format!("{project}.jar")),
                filename: format!("{project}.jar"),
                size: Files::BODY.len() as u64,
                checksum: None,
                unhashed: false,
            },
            primary: true,
        }],
        dependencies: deps
            .iter()
            .map(|d| proto::content::ContentDependency {
                project_id: (*d).to_string(),
                kind: proto::content::DependencyKind::Required,
                ..proto::content::ContentDependency::default()
            })
            .collect(),
        ..ContentVersion::default()
    }
}

/// The smallest HTTP server that can hand back a jar, so an install writes real
/// bytes without reaching a platform.
pub struct Files {
    port: u16,
}

impl Files {
    pub const BODY: &'static [u8] = b"PK\x03\x04 not really a jar";
    /// What a `.sha1` sidecar says of [`Files::BODY`], with the file name
    /// `sha1sum` appends; a path naming `nosum` has no sidecar.
    pub const BODY_SHA1: &'static str = "32a22d349740b9065493b697ae61279f4f85aea2";
    /// An index naming no objects: the assets pass has nothing to fetch, but
    /// still has to find and parse one.
    pub const ASSET_INDEX: &'static [u8] = br#"{"objects":{}}"#;

    pub async fn serve() -> Files {
        Files::serve_pack(Vec::new()).await
    }

    /// Serves `pack` for every `.zip` path, and the opaque body for the rest.
    pub async fn serve_pack(pack: Vec<u8>) -> Files {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let pack = Arc::new(pack);
        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    return;
                };
                let pack = pack.clone();
                tokio::spawn(async move {
                    use tokio::io::{AsyncReadExt, AsyncWriteExt};
                    let mut scratch = [0u8; 1024];
                    let read = socket.read(&mut scratch).await.unwrap_or(0);
                    let request = String::from_utf8_lossy(&scratch[..read]).to_string();
                    // An asset index has to parse; everything else is opaque
                    // bytes as far as a materialize is concerned.
                    let path = request.split_whitespace().nth(1).unwrap_or("/");
                    let sidecar = format!("{}  file.jar\n", Files::BODY_SHA1);
                    let (status, body): (&str, &[u8]) = match path {
                        path if path.ends_with(".sha1") && path.contains("nosum") => {
                            ("404 Not Found", b"")
                        }
                        path if path.ends_with(".sha1") => ("200 OK", sidecar.as_bytes()),
                        path if path.contains(".json") => ("200 OK", Files::ASSET_INDEX),
                        path if path.ends_with(".zip") && !pack.is_empty() => ("200 OK", &pack[..]),
                        _ => ("200 OK", Files::BODY),
                    };
                    let head = format!(
                        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = socket.write_all(head.as_bytes()).await;
                    let _ = socket.write_all(body).await;
                    let _ = socket.flush().await;
                });
            }
        });
        Files { port }
    }

    pub fn url(&self, name: &str) -> String {
        format!("http://127.0.0.1:{}/{name}", self.port)
    }
}

/// Register a Java runtime on disk so `ensure_java` finds it instead of
/// resolving one upstream — the store scans its directory, so the disk is the
/// only seam a test needs.
pub fn java_runtime(home: &std::path::Path, major: i32) {
    let install = home.join("java").join(format!("fixture-{major}"));
    let bin = install.join("bin");
    std::fs::create_dir_all(&bin).expect("java dir");
    let exe = if cfg!(windows) { "java.exe" } else { "java" };
    std::fs::write(bin.join(exe), b"#!/bin/sh\nexit 0\n").expect("java binary");
    std::fs::write(
        install.join("runtime.json"),
        serde_json::json!({
            "vendor": "fixture",
            "major": major,
            "release_name": format!("jdk-{major}"),
            "executable": format!("bin/{exe}"),
        })
        .to_string(),
    )
    .expect("runtime record");
}

/// Sign an account in on disk, with a token far enough from expiry that
/// `access_token` hands it back rather than refreshing it upstream.
pub fn account(home: &std::path::Path, name: &str) -> String {
    let uuid = "00000000000000000000000000000001".to_string();
    let far_future = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs() as i64
        + 86_400;
    std::fs::create_dir_all(home).expect("home");
    std::fs::write(
        home.join("accounts.json"),
        serde_json::json!({
            "accounts": [{
                "uuid": uuid,
                "name": name,
                "refreshToken": "fixture-refresh",
                "accessToken": "fixture-access",
                "expiresAt": far_future,
                "needsReauth": false,
            }],
            "defaultUuid": uuid,
        })
        .to_string(),
    )
    .expect("accounts.json");
    uuid
}
