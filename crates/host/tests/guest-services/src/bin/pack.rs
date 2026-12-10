#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/content/wit"],
    inline: "package test:pack; world guest { include hestia:content/pack-plugin@0.1.0; import hestia:kernel/download@0.1.0; }",
    world: "guest",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use crate::exports::hestia::content::pack_provider::{
    Delegate, Guest, Member, OverrideTrees, PackCopy, PackDecl, PackFile, PackRead, PackWritten,
    WriteQuery,
};
use crate::hestia::content::types::{Artifact, SideSupport};
use crate::hestia::kernel::download;
use crate::hestia::kernel::types::PluginError;

struct Replay;

fn manifest(members: &[Member]) -> Result<&Member, PluginError> {
    members
        .iter()
        .find(|member| member.path == "pack.json")
        .ok_or_else(|| PluginError::Invalid("no pack.json".into()))
}

fn values<'a>(member: &'a Member, key: &'a str) -> impl Iterator<Item = &'a str> {
    member
        .text
        .lines()
        .filter_map(move |line| line.strip_prefix(key)?.strip_prefix('='))
}

impl Guest for Replay {
    fn info() -> PackDecl {
        PackDecl {
            id: "replay".into(),
            name: "Replay".into(),
            members: vec!["pack.json".into(), "extras/*.txt".into()],
            extension: "replay".into(),
        }
    }

    fn claims(members: Vec<Member>) -> bool {
        manifest(&members).is_ok_and(|member| !member.text.contains("decline"))
    }

    fn read(members: Vec<Member>) -> Result<PackRead, PluginError> {
        let member = manifest(&members)?;
        if let Some(url) = values(member, "fetch").next() {
            download::fetch(url, "fetched.json", None)?;
        }
        let resolve = member.text.contains("delegate").then(|| Delegate {
            source: "acme".into(),
            manifest: values(member, "manifest").next().unwrap_or_default().into(),
        });
        Ok(PackRead {
            name: values(member, "name").next().unwrap_or_default().into(),
            version_number: "1".into(),
            game_version: "1.21".into(),
            loader: values(member, "loader").next().map(str::to_owned),
            loader_version: None,
            files: values(member, "file")
                .map(|path| PackFile {
                    path: path.into(),
                    artifact: Artifact {
                        url: format!("https://cdn.example.test/{path}"),
                        filename: "ignored.jar".into(),
                        size: 0,
                        checksum: None,
                        unhashed: false,
                    },
                    client: SideSupport::Required,
                    server: SideSupport::Unknown,
                })
                .collect(),
            resolve,
            overrides: OverrideTrees {
                shared: values(member, "tree").map(str::to_owned).collect(),
                client: Vec::new(),
                server: Vec::new(),
            },
            memory: values(member, "memory").next().map(str::to_owned),
            jvm_args: values(member, "jvm").next().map(str::to_owned),
            icon: values(member, "icon").next().map(str::to_owned),
        })
    }

    fn write(query: WriteQuery) -> Result<PackWritten, PluginError> {
        Ok(PackWritten {
            members: vec![Member {
                path: "pack.json".into(),
                text: format!("name={}\n", query.instance.name),
            }],
            copies: query
                .files
                .iter()
                .map(|path| PackCopy {
                    entry_path: path.clone(),
                    archive_path: format!("overrides/{path}"),
                })
                .collect(),
            warnings: Vec::new(),
        })
    }
}

export!(Replay);
