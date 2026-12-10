use proto::content::{
    ContentAddItem, ContentDependency, ContentDone, ContentFile, ContentKind, ContentProject,
    ContentUpdate, ContentVersion, DependencyKind, GalleryImage, InstalledContent, ReleaseChannel,
    SearchQuery, SearchResult, SearchSort, SideSupport, VersionQuery,
};
use proto::download::{Checksum, HashAlgorithm};
use proto::error::EntryKind;
use proto::minecraft::{Artifact, Edition};
use proto::provider::pack::{
    ManifestDelegate, OverrideTrees, PackCopy, PackInfo, PackInstance, PackMember, PackRead,
    PackWritten, PoolItem, WriteQuery,
};

use super::bindings::exports::hestia::content::pack_provider as pack;
use super::bindings::hestia::content::types as wit;
use super::records::{PackDecl, SourceDecl, UrlRef};
use crate::runtime::bindings::hestia::kernel::types::PluginError;

macro_rules! mirror {
    ($proto:ty, $wit:ty { $($variant:ident),+ $(,)? }) => {
        impl From<$proto> for $wit {
            fn from(value: $proto) -> Self {
                match value { $(<$proto>::$variant => <$wit>::$variant),+ }
            }
        }

        impl From<$wit> for $proto {
            fn from(value: $wit) -> Self {
                match value { $(<$wit>::$variant => <$proto>::$variant),+ }
            }
        }
    };
}

mirror!(EntryKind, wit::EntryKind { Server, Instance });
mirror!(Edition, wit::Edition { Java, Bedrock });
mirror!(
    ContentKind,
    wit::ContentKind {
        Mod,
        Modpack,
        ResourcePack,
        Shader,
        DataPack,
        Plugin,
        BehaviorPack
    }
);
mirror!(
    SideSupport,
    wit::SideSupport {
        Required,
        Optional,
        Unsupported,
        Unknown
    }
);
mirror!(
    ReleaseChannel,
    wit::ReleaseChannel {
        Release,
        Beta,
        Alpha
    }
);
mirror!(
    DependencyKind,
    wit::DependencyKind {
        Required,
        Optional,
        Incompatible,
        Embedded
    }
);
mirror!(
    SearchSort,
    wit::SearchSort {
        Relevance,
        Downloads,
        Follows,
        Newest,
        Updated
    }
);
mirror!(
    HashAlgorithm,
    wit::HashAlgorithm {
        Sha1,
        Sha256,
        Sha512
    }
);

impl From<Checksum> for wit::Checksum {
    fn from(checksum: Checksum) -> Self {
        wit::Checksum {
            algorithm: checksum.algorithm.into(),
            hex: checksum.hex,
        }
    }
}

impl From<wit::Checksum> for Checksum {
    fn from(checksum: wit::Checksum) -> Self {
        Checksum {
            algorithm: checksum.algorithm.into(),
            hex: checksum.hex,
        }
    }
}

impl From<Artifact> for wit::Artifact {
    fn from(artifact: Artifact) -> Self {
        wit::Artifact {
            url: artifact.url,
            filename: artifact.filename,
            size: artifact.size,
            checksum: artifact.checksum.map(Into::into),
            unhashed: artifact.unhashed,
        }
    }
}

impl From<wit::Artifact> for Artifact {
    fn from(artifact: wit::Artifact) -> Self {
        Artifact {
            url: artifact.url,
            filename: artifact.filename,
            size: artifact.size,
            checksum: artifact.checksum.map(Into::into),
            unhashed: artifact.unhashed,
        }
    }
}

impl From<ContentProject> for wit::ContentProject {
    fn from(project: ContentProject) -> Self {
        wit::ContentProject {
            source: project.source,
            id: project.id,
            slug: project.slug,
            kind: project.kind.into(),
            kinds: project.kinds.into_iter().map(Into::into).collect(),
            title: project.title,
            description: project.description,
            body: project.body,
            author: project.author,
            categories: project.categories,
            downloads: project.downloads,
            follows: project.follows,
            icon_url: project.icon_url,
            gallery: project
                .gallery
                .into_iter()
                .map(|image| wit::GalleryImage {
                    url: image.url,
                    featured: image.featured,
                    title: image.title,
                    description: image.description,
                })
                .collect(),
            client_side: project.client_side.into(),
            server_side: project.server_side.into(),
        }
    }
}

impl From<wit::ContentProject> for ContentProject {
    fn from(project: wit::ContentProject) -> Self {
        ContentProject {
            source: project.source,
            id: project.id,
            slug: project.slug,
            kind: project.kind.into(),
            kinds: project.kinds.into_iter().map(Into::into).collect(),
            title: project.title,
            description: project.description,
            body: project.body,
            author: project.author,
            categories: project.categories,
            downloads: project.downloads,
            follows: project.follows,
            icon_url: project.icon_url,
            gallery: project
                .gallery
                .into_iter()
                .map(|image| GalleryImage {
                    url: image.url,
                    featured: image.featured,
                    title: image.title,
                    description: image.description,
                })
                .collect(),
            client_side: project.client_side.into(),
            server_side: project.server_side.into(),
        }
    }
}

impl From<ContentVersion> for wit::ContentVersion {
    fn from(version: ContentVersion) -> Self {
        wit::ContentVersion {
            source: version.source,
            id: version.id,
            project_id: version.project_id,
            name: version.name,
            version_number: version.version_number,
            channel: version.channel.into(),
            game_versions: version.game_versions,
            loaders: version.loaders,
            featured: version.featured,
            date_published: version.date_published,
            downloads: version.downloads,
            files: version
                .files
                .into_iter()
                .map(|file| wit::ContentFile {
                    artifact: file.artifact.into(),
                    primary: file.primary,
                })
                .collect(),
            dependencies: version
                .dependencies
                .into_iter()
                .map(|dependency| wit::ContentDependency {
                    project_id: dependency.project_id,
                    version_id: dependency.version_id,
                    kind: dependency.kind.into(),
                })
                .collect(),
        }
    }
}

impl From<wit::ContentVersion> for ContentVersion {
    fn from(version: wit::ContentVersion) -> Self {
        ContentVersion {
            source: version.source,
            id: version.id,
            project_id: version.project_id,
            name: version.name,
            version_number: version.version_number,
            channel: version.channel.into(),
            game_versions: version.game_versions,
            loaders: version.loaders,
            featured: version.featured,
            date_published: version.date_published,
            downloads: version.downloads,
            files: version
                .files
                .into_iter()
                .map(|file| ContentFile {
                    artifact: file.artifact.into(),
                    primary: file.primary,
                })
                .collect(),
            dependencies: version
                .dependencies
                .into_iter()
                .map(|dependency| ContentDependency {
                    project_id: dependency.project_id,
                    version_id: dependency.version_id,
                    kind: dependency.kind.into(),
                })
                .collect(),
        }
    }
}

impl From<SearchQuery> for wit::SearchQuery {
    fn from(query: SearchQuery) -> Self {
        wit::SearchQuery {
            source: query.source,
            kind: query.kind.into(),
            query: query.query,
            loaders: query.loaders,
            game_version: query.game_version,
            categories: query.categories,
            sort: query.sort.into(),
            limit: query.limit,
            offset: query.offset,
        }
    }
}

impl From<wit::SearchQuery> for SearchQuery {
    fn from(query: wit::SearchQuery) -> Self {
        SearchQuery {
            source: query.source,
            kind: query.kind.into(),
            query: query.query,
            loaders: query.loaders,
            game_version: query.game_version,
            categories: query.categories,
            sort: query.sort.into(),
            limit: query.limit,
            offset: query.offset,
        }
    }
}

impl From<SearchResult> for wit::SearchResult {
    fn from(result: SearchResult) -> Self {
        wit::SearchResult {
            hits: result.hits.into_iter().map(Into::into).collect(),
            offset: result.offset,
            limit: result.limit,
            total: result.total,
        }
    }
}

impl From<wit::SearchResult> for SearchResult {
    fn from(result: wit::SearchResult) -> Self {
        SearchResult {
            hits: result.hits.into_iter().map(Into::into).collect(),
            offset: result.offset,
            limit: result.limit,
            total: result.total,
        }
    }
}

impl From<VersionQuery> for wit::VersionQuery {
    fn from(query: VersionQuery) -> Self {
        wit::VersionQuery {
            source: query.source,
            project: query.project,
            loaders: query.loaders,
            game_version: query.game_version,
        }
    }
}

impl From<wit::VersionQuery> for VersionQuery {
    fn from(query: wit::VersionQuery) -> Self {
        VersionQuery {
            source: query.source,
            project: query.project,
            loaders: query.loaders,
            game_version: query.game_version,
        }
    }
}

impl From<wit::SourceDecl> for SourceDecl {
    fn from(decl: wit::SourceDecl) -> Self {
        SourceDecl {
            id: decl.id,
            name: decl.name,
            kinds: decl.kinds.into_iter().map(Into::into).collect(),
            editions: decl.editions.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<proto::content::ContentSource> for wit::SourceDecl {
    fn from(source: proto::content::ContentSource) -> Self {
        wit::SourceDecl {
            id: source.id,
            name: source.name,
            kinds: source.kinds.into_iter().map(Into::into).collect(),
            editions: source.editions.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<super::bindings::exports::hestia::content::content_provider::UrlRef> for UrlRef {
    fn from(found: super::bindings::exports::hestia::content::content_provider::UrlRef) -> Self {
        UrlRef {
            project: found.project,
            version: found.version,
            kind: found.kind.map(Into::into),
        }
    }
}

impl From<InstalledContent> for wit::InstalledContent {
    fn from(item: InstalledContent) -> Self {
        wit::InstalledContent {
            kind: item.kind.into(),
            source: item.source,
            project_id: item.project_id,
            slug: item.slug,
            title: item.title,
            version_id: item.version_id,
            version_number: item.version_number,
            filename: item.filename,
            sha1: item.sha1,
            url: item.url,
            origin: item.origin,
            enabled: item.enabled,
            held: item.held,
            worlds: item.worlds,
        }
    }
}

impl From<ContentUpdate> for wit::ContentUpdate {
    fn from(update: ContentUpdate) -> Self {
        wit::ContentUpdate {
            kind: update.kind.into(),
            title: update.title,
            held: update.held,
            filename: update.filename,
            project_id: update.project_id,
            current_version_id: update.current_version_id,
            current_version_number: update.current_version_number,
            latest_version_id: update.latest_version_id,
            latest_version_number: update.latest_version_number,
            updatable: update.updatable,
        }
    }
}

impl From<wit::AddItem> for ContentAddItem {
    fn from(item: wit::AddItem) -> Self {
        ContentAddItem {
            project: item.project,
            version: item.version,
            url: item.url,
            source: item.source,
            ..ContentAddItem::default()
        }
    }
}

impl From<ContentAddItem> for wit::AddItem {
    fn from(item: ContentAddItem) -> Self {
        wit::AddItem {
            project: item.project,
            version: item.version,
            url: item.url,
            source: item.source,
        }
    }
}

impl From<ContentDone> for wit::Installed {
    fn from(done: ContentDone) -> Self {
        wit::Installed {
            items: done.items.into_iter().map(Into::into).collect(),
            failures: done
                .failures
                .into_iter()
                .map(|failure| format!("{}: {}", failure.item, failure.error))
                .collect(),
        }
    }
}

impl From<PackMember> for pack::Member {
    fn from(member: PackMember) -> Self {
        pack::Member {
            path: member.path,
            text: member.text,
        }
    }
}

impl From<pack::Member> for PackMember {
    fn from(member: pack::Member) -> Self {
        PackMember {
            path: member.path,
            text: member.text,
        }
    }
}

impl From<pack::PackDecl> for PackDecl {
    fn from(decl: pack::PackDecl) -> Self {
        PackDecl {
            id: decl.id,
            info: PackInfo {
                name: decl.name,
                members: decl.members,
                extension: decl.extension,
            },
        }
    }
}

impl TryFrom<pack::PackRead> for PackRead {
    type Error = PluginError;

    fn try_from(read: pack::PackRead) -> Result<Self, PluginError> {
        let resolve = read
            .resolve
            .map(|delegate| {
                let manifest = serde_json::from_str(&delegate.manifest).map_err(|error| {
                    PluginError::Invalid(format!("the delegated manifest is not JSON: {error}"))
                })?;
                Ok::<_, PluginError>(ManifestDelegate {
                    source: delegate.source,
                    manifest,
                })
            })
            .transpose()?;
        Ok(PackRead {
            pack: proto::content::ResolvedModpack {
                name: read.name,
                version_number: read.version_number,
                game_version: read.game_version,
                loader: read.loader,
                loader_version: read.loader_version,
                files: read
                    .files
                    .into_iter()
                    .map(|file| proto::content::ModpackFile {
                        path: file.path,
                        artifact: file.artifact.into(),
                        client: file.client.into(),
                        server: file.server.into(),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            },
            resolve,
            overrides: OverrideTrees {
                shared: read.overrides.shared,
                client: read.overrides.client,
                server: read.overrides.server,
            },
            memory: read.memory,
            jvm_args: read.jvm_args,
            icon: read.icon,
        })
    }
}

impl From<&WriteQuery> for pack::WriteQuery {
    fn from(query: &WriteQuery) -> Self {
        let PackInstance {
            name,
            game_version,
            loader,
            loader_version,
        } = query.instance.clone();
        pack::WriteQuery {
            instance: pack::PackInstance {
                name,
                game_version,
                loader,
                loader_version,
            },
            files: query.files.clone(),
            content: query.content.iter().map(pool_item).collect(),
        }
    }
}

fn pool_item(item: &PoolItem) -> pack::PoolItem {
    pack::PoolItem {
        path: item.path.clone(),
        referenceable: item.referenceable,
        size: item.size,
        sha512: item.sha512.clone(),
        item: item.item.clone().into(),
    }
}

impl From<pack::PackWritten> for PackWritten {
    fn from(written: pack::PackWritten) -> Self {
        PackWritten {
            members: written.members.into_iter().map(Into::into).collect(),
            copies: written
                .copies
                .into_iter()
                .map(|copy| PackCopy {
                    entry_path: copy.entry_path,
                    archive_path: copy.archive_path,
                })
                .collect(),
            warnings: written.warnings,
        }
    }
}
