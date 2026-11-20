//! Fills the flavor roster through `hestia:game/flavor-provider`: `loom`, a Java
//! flavor, and `slate`, a Bedrock one on a native server. It names its files on
//! `cdn.example.test`, except where a version asks it to misbehave: `extra`
//! plans a file nobody built, `stranger` plans one from another host, and
//! `escape`, `absolute` and `args` name paths outside the entry.

#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/game/wit"],
    inline: "package test:flavor; world guest { include hestia:game/flavor-plugin@0.1.0; import hestia:kernel/download@0.1.0; }",
    world: "guest",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use crate::exports::hestia::game::flavor_provider::{
    FlavorDecl, Guest, PlannedFile, Prerequisite,
};
use crate::hestia::game::types::{
    ArgsFile, Artifact, AssetIndex, Checksum, ContentKind, Edition, GameVersion, HashAlgorithm,
    InstanceProfile, JavaServer, NativeServer, Os, ServerJar, ServerLaunch, ServerProfile,
    ServerRuntime, Side, VersionKind,
};
use crate::hestia::kernel::download;
use crate::hestia::kernel::types::PluginError;

struct Loom;

fn artifact(file: &str) -> Artifact {
    Artifact {
        url: format!("https://cdn.example.test/{file}"),
        filename: file.to_owned(),
        size: 0,
        checksum: Some(Checksum {
            algorithm: HashAlgorithm::Sha256,
            hex: "0".repeat(64),
        }),
        unhashed: false,
    }
}

fn known(flavor: &str) -> Result<(), PluginError> {
    match flavor {
        "loom" | "slate" => Ok(()),
        other => Err(PluginError::NotFound(other.to_owned())),
    }
}

impl Guest for Loom {
    fn flavors() -> Vec<FlavorDecl> {
        vec![
            FlavorDecl {
                id: "loom".into(),
                name: "Loom".into(),
                summary: "A flavor that exists only in tests".into(),
                edition: Edition::Java,
                sides: vec![Side::Server, Side::Client],
                platforms: Vec::new(),
                loads: Some(ContentKind::Mod),
                requires: vec![Prerequisite {
                    command: "loomctl".into(),
                    name: "Loom".into(),
                    url: "https://cdn.example.test/loomctl".into(),
                }],
                loader: Some("loom-loader".into()),
                compatible: vec!["fabric".into()],
                interchange: vec![("mrpack".into(), "loom-loader".into())],
            },
            FlavorDecl {
                id: "slate".into(),
                name: "Slate".into(),
                summary: "A Bedrock server that is its own program".into(),
                edition: Edition::Bedrock,
                sides: vec![Side::Server],
                platforms: vec![Os::Linux, Os::Windows],
                loads: None,
                requires: Vec::new(),
                loader: None,
                compatible: Vec::new(),
                interchange: Vec::new(),
            },
        ]
    }

    fn versions(flavor: String) -> Result<Vec<GameVersion>, PluginError> {
        known(&flavor)?;
        Ok(vec![GameVersion {
            id: "1.21".into(),
            kind: VersionKind::Release,
            stable: true,
        }])
    }

    fn loader_versions(flavor: String, game: String) -> Result<Vec<String>, PluginError> {
        known(&flavor)?;
        if game == "online" {
            download::fetch("https://cdn.example.test/loaders.json", "loaders.json", None)?;
        }
        Ok(vec!["0.16.0".into()])
    }

    fn resolve_server(
        flavor: String,
        version: String,
        loader_version: Option<String>,
    ) -> Result<ServerProfile, PluginError> {
        let runtime = match flavor.as_str() {
            "loom" => ServerRuntime::Java(JavaServer {
                jar: ServerJar::Download(artifact("loom-server.jar")),
                launch: match version.as_str() {
                    "args" => ServerLaunch::ArgsFile(ArgsFile {
                        path: "../args.txt".into(),
                        alternatives: Vec::new(),
                    }),
                    _ => ServerLaunch::Jar,
                },
                java_major: 21,
                jvm_args: Vec::new(),
            }),
            "slate" => ServerRuntime::Native(NativeServer {
                archive: artifact("slate.zip"),
                executable: match version.as_str() {
                    "escape" => "../slate-server".into(),
                    "absolute" => "/bin/sh".into(),
                    _ => "slate-server".into(),
                },
                env: vec![("LD_LIBRARY_PATH".into(), ".".into())],
            }),
            other => return Err(PluginError::NotFound(other.to_owned())),
        };
        Ok(ServerProfile {
            flavor,
            game_version: version,
            loader_version,
            runtime,
        })
    }

    fn resolve_client(
        flavor: String,
        version: String,
        loader_version: Option<String>,
    ) -> Result<InstanceProfile, PluginError> {
        if flavor != "loom" {
            return Err(PluginError::Unsupported);
        }
        Ok(InstanceProfile {
            flavor,
            game_version: version.clone(),
            loader_version,
            client: artifact("loom-client.jar"),
            libraries: Vec::new(),
            natives: Vec::new(),
            asset_index: AssetIndex {
                id: version,
                artifact: artifact("assets.json"),
                total_size: 0,
            },
            java_major: 21,
            main_class: "loom.Main".into(),
            jvm_args: Vec::new(),
            game_args: Vec::new(),
        })
    }

    fn install_plan(
        flavor: String,
        _side: Side,
        version: String,
        _loader_version: Option<String>,
        built: Vec<String>,
    ) -> Result<Vec<PlannedFile>, PluginError> {
        known(&flavor)?;
        let mut files: Vec<PlannedFile> = built
            .into_iter()
            .map(|path| PlannedFile {
                artifact: artifact(&path),
                path,
            })
            .collect();
        match version.as_str() {
            "extra" => files.insert(
                0,
                PlannedFile {
                    artifact: artifact("extra.jar"),
                    path: "extra.jar".into(),
                },
            ),
            "stranger" => {
                for file in &mut files {
                    file.artifact.url = format!("https://evil.example.test/{}", file.path);
                }
            }
            _ => {}
        }
        Ok(files)
    }
}

export!(Loom);
