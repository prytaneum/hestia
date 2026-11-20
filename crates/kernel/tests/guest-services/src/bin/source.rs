#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/content/wit"],
    inline: "package test:source; world guest { include hestia:content/source-plugin@0.1.0; include hestia:content/host@0.1.0; import hestia:kernel/download@0.1.0; }",
    world: "guest",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use crate::exports::hestia::content::content_provider::{Guest, UrlRef};
use crate::hestia::content::types::{
    AddItem, Artifact, ContentFile, ContentKind, ContentProject, ContentVersion, Edition, Entry,
    EntryKind, ReleaseChannel, SearchQuery, SearchResult, SideSupport, SourceDecl, VersionQuery,
};
use crate::hestia::content::{content_install, content_read};
use crate::hestia::kernel::download;
use crate::hestia::kernel::types::PluginError;

struct Acme;

fn project(id: &str) -> ContentProject {
    ContentProject {
        source: "someone-else".into(),
        id: id.into(),
        slug: id.into(),
        kind: ContentKind::Mod,
        kinds: vec![ContentKind::Mod],
        title: id.to_uppercase(),
        description: String::new(),
        body: String::new(),
        author: "acme".into(),
        categories: Vec::new(),
        downloads: 1,
        follows: 0,
        icon_url: String::new(),
        gallery: Vec::new(),
        client_side: SideSupport::Unknown,
        server_side: SideSupport::Unknown,
    }
}

fn entry(id: &str) -> Entry {
    Entry {
        kind: EntryKind::Server,
        id: id.into(),
    }
}

impl Guest for Acme {
    fn info() -> SourceDecl {
        SourceDecl {
            id: "acme".into(),
            name: "Acme".into(),
            kinds: vec![ContentKind::Mod],
            editions: vec![Edition::Java],
        }
    }

    fn search(query: SearchQuery) -> Result<SearchResult, PluginError> {
        Ok(SearchResult {
            hits: vec![project(&query.query)],
            offset: 0,
            limit: query.limit,
            total: 1,
        })
    }

    fn project(id: String, _: Option<ContentKind>) -> Result<ContentProject, PluginError> {
        match id.split_once(':') {
            Some(("read", entry_id)) => {
                let kind = ContentKind::Mod;
                content_read::search(&SearchQuery {
                    source: "acme".into(),
                    kind,
                    query: "sodium".into(),
                    loaders: Vec::new(),
                    game_version: None,
                    categories: Vec::new(),
                    sort: crate::hestia::content::types::SearchSort::Relevance,
                    limit: 5,
                    offset: 0,
                })?;
                let installed = content_read::installed(&entry(entry_id), kind)?;
                Ok(project(&installed.len().to_string()))
            }
            Some(("install", entry_id)) => {
                let done = content_install::add(
                    &entry(entry_id),
                    ContentKind::Mod,
                    "acme",
                    &[AddItem {
                        project: "sodium".into(),
                        version: String::new(),
                        url: String::new(),
                        source: String::new(),
                    }],
                )?;
                Ok(project(&done.items.len().to_string()))
            }
            _ if id == "online" => {
                download::fetch("https://cdn.example.test/online.json", "online.json", None)?;
                Ok(project(&id))
            }
            _ if id == "missing" => Err(PluginError::NotFound(id)),
            _ => Ok(project(&id)),
        }
    }

    fn versions(query: VersionQuery) -> Result<Vec<ContentVersion>, PluginError> {
        let filename = match query.project.as_str() {
            "evil" => "../evil.jar",
            _ => "acme.jar",
        };
        Ok(vec![ContentVersion {
            source: "someone-else".into(),
            id: "v1".into(),
            project_id: query.project,
            name: "One".into(),
            version_number: "1.0.0".into(),
            channel: ReleaseChannel::Release,
            game_versions: vec!["1.21".into()],
            loaders: Vec::new(),
            featured: true,
            date_published: String::new(),
            downloads: 1,
            files: vec![ContentFile {
                artifact: Artifact {
                    url: "https://cdn.example.test/acme.jar".into(),
                    filename: filename.into(),
                    size: 0,
                    checksum: None,
                    unhashed: false,
                },
                primary: true,
            }],
            dependencies: Vec::new(),
        }])
    }

    fn resolve_url(url: String) -> Result<Option<UrlRef>, PluginError> {
        match url.strip_suffix("/acme") {
            Some(_) => Ok(Some(UrlRef {
                project: "acme".into(),
                version: None,
                kind: Some(ContentKind::Mod),
            })),
            None => Err(PluginError::Unsupported),
        }
    }
}

export!(Acme);
