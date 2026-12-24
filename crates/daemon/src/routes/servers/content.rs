use api::content::{
    CheckContent, CheckedContent, Compatibility, ContentFile, ContentKind, ContentRequest,
    ContentSource, ContentToggle, ContentUpdate, ImportedContent, InstallContent, InstallReport,
    ListContent, ListContentUpdates, Project, RemoveContent, SearchContent, ToggleContent,
    ToggledContent, UploadContent,
};
use common::pagination::{Page, Paginated};
use minecraft::content as domain;
use minecraft::server::{ContentSearch, ServerContent};
use tokio::io::AsyncRead;

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, search)
        .add(Access::Paired, updates)
        .add(Access::Paired, check)
        .add(Access::Paired, install)
        .add(Access::Paired, toggle)
        .add(Access::Paired, remove)
        .upload(Access::Paired, upload);
}

async fn list(
    ctx: Ctx,
    ListContent { server, kind }: ListContent,
    (): (),
) -> Result<Vec<ContentFile>, ApiError> {
    let files = ctx
        .state
        .servers()
        .content(&server, kind.map(domain_kind))
        .await?;
    Ok(files
        .into_iter()
        .map(|ServerContent { kind, folder, file }| ContentFile {
            kind: wire_kind(kind),
            folder,
            file_name: file.file_name,
            name: file.name,
            enabled: file.enabled,
            size: file.size,
            source: file.source.map(source),
        })
        .collect())
}

async fn search(ctx: Ctx, query: SearchContent, (): ()) -> Result<Paginated<Project>, ApiError> {
    let search = ContentSearch {
        provider: query.provider.as_deref().map(provider),
        kind: query.kind.map(domain_kind),
        text: query.text,
        page: Page {
            page: query.page,
            page_size: query.page_size,
        },
    };
    let found = ctx
        .state
        .servers()
        .search_content(&query.server, search)
        .await?;
    Ok(found.map(project))
}

async fn updates(
    ctx: Ctx,
    ListContentUpdates { server, kind }: ListContentUpdates,
    (): (),
) -> Result<Vec<ContentUpdate>, ApiError> {
    let updates = ctx
        .state
        .servers()
        .content_updates(&server, kind.map(domain_kind))
        .await?;
    Ok(updates
        .into_iter()
        .map(
            |(kind, domain::Update { file_name, version })| ContentUpdate {
                kind: wire_kind(kind),
                file_name,
                provider: version.provider.to_string(),
                project_id: version.project_id,
                version_id: version.id,
                version: version.number,
            },
        )
        .collect())
}

async fn check(
    ctx: Ctx,
    CheckContent {
        server,
        software,
        game_version,
    }: CheckContent,
    (): (),
) -> Result<Vec<CheckedContent>, ApiError> {
    let checked = ctx
        .state
        .servers()
        .content_compatibility(&server, software.as_deref(), game_version)
        .await?;
    Ok(checked
        .into_iter()
        .map(|(kind, file, found)| CheckedContent {
            kind: wire_kind(kind),
            file_name: file.file_name,
            name: file.name,
            compatibility: compatibility(found),
        })
        .collect())
}

async fn install(
    ctx: Ctx,
    InstallContent { server }: InstallContent,
    request: ContentRequest,
) -> Result<InstallReport, ApiError> {
    let request = minecraft::server::ContentRequest {
        provider: request.provider.as_deref().map(provider),
        kind: request.kind.map(domain_kind),
        project_id: request.project_id,
        version_id: request.version_id,
    };
    let report = ctx
        .state
        .servers()
        .install_content(&server, request)
        .await?;
    Ok(InstallReport {
        installed: report.installed,
        missing: report.missing,
    })
}

async fn upload(
    ctx: Ctx,
    UploadContent { server, name }: UploadContent,
    file: impl AsyncRead + Send + Unpin,
) -> Result<ImportedContent, ApiError> {
    let servers = ctx.state.servers();
    let imported = servers.import_content(&server, &name, file).await?;
    Ok(ImportedContent {
        kind: wire_kind(imported.kind),
        name: imported.name,
        source: imported.source.map(source),
    })
}

async fn toggle(
    ctx: Ctx,
    ToggleContent { server, file }: ToggleContent,
    ContentToggle { enabled }: ContentToggle,
) -> Result<ToggledContent, ApiError> {
    let servers = ctx.state.servers();
    let file_name = servers.toggle_content(&server, &file, enabled).await?;
    Ok(ToggledContent { file_name })
}

async fn remove(
    ctx: Ctx,
    RemoveContent { server, file }: RemoveContent,
    (): (),
) -> Result<(), ApiError> {
    Ok(ctx.state.servers().remove_content(&server, &file).await?)
}

pub fn provider(id: &str) -> domain::ProviderId {
    let Ok(id) = id.parse();
    id
}

pub fn project(project: domain::Project) -> Project {
    Project {
        provider: project.provider.to_string(),
        kind: wire_kind(project.kind),
        id: project.id,
        reference: project.reference,
        title: project.title,
        summary: project.summary,
        author: project.author,
        icon_url: project.icon_url,
        downloads: project.downloads,
        url: project.url,
    }
}

fn source(source: domain::Source) -> ContentSource {
    ContentSource {
        provider: source.provider.to_string(),
        project_id: source.project_id,
        version_id: source.version_id,
        title: source.title,
        version: source.version,
        icon_url: source.icon_url,
        url: source.url,
    }
}

fn compatibility(compatibility: domain::Compatibility) -> Compatibility {
    match compatibility {
        domain::Compatibility::Supported => Compatibility::Supported,
        domain::Compatibility::Outdated { version } => Compatibility::Outdated { version },
        domain::Compatibility::Unsupported => Compatibility::Unsupported,
        domain::Compatibility::Unknown => Compatibility::Unknown,
    }
}

pub fn wire_kind(kind: domain::ContentKind) -> ContentKind {
    match kind {
        domain::ContentKind::Mod => ContentKind::Mod,
        domain::ContentKind::Plugin => ContentKind::Plugin,
        domain::ContentKind::ResourcePack => ContentKind::ResourcePack,
        domain::ContentKind::ShaderPack => ContentKind::ShaderPack,
        domain::ContentKind::DataPack => ContentKind::DataPack,
        domain::ContentKind::World => ContentKind::World,
        domain::ContentKind::Modpack => ContentKind::Modpack,
    }
}

pub fn domain_kind(kind: ContentKind) -> domain::ContentKind {
    match kind {
        ContentKind::Mod => domain::ContentKind::Mod,
        ContentKind::Plugin => domain::ContentKind::Plugin,
        ContentKind::ResourcePack => domain::ContentKind::ResourcePack,
        ContentKind::ShaderPack => domain::ContentKind::ShaderPack,
        ContentKind::DataPack => domain::ContentKind::DataPack,
        ContentKind::World => domain::ContentKind::World,
        ContentKind::Modpack => domain::ContentKind::Modpack,
    }
}
