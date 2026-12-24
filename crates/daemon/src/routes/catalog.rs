use api::catalog::{
    BodyFormat, Category, Channel, ContentTarget, Environment, GetProject, KeyStatus,
    ListCategories, ListProjectVersions, ListProviders, ProjectDetails, ProjectVersion,
    ProviderInfo, ProviderKey, RemoveProviderKey, SearchCatalog, SearchQuery, SetProviderKey, Sort,
    VersionFile, VersionQuery,
};
use api::content::Project;
use common::pagination::Paginated;
use minecraft::content as domain;

use super::servers::content::{domain_kind, project, provider, wire_kind};
use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, providers)
        .add(Access::Paired, search)
        .add(Access::Paired, categories)
        .add(Access::Paired, details)
        .add(Access::Paired, versions)
        .add(Access::Paired, set_key)
        .add(Access::Paired, remove_key);
}

async fn providers(ctx: Ctx, _: ListProviders, (): ()) -> Result<Vec<ProviderInfo>, ApiError> {
    let found = ctx.state.content().providers().await?;
    Ok(found
        .into_iter()
        .map(|info| ProviderInfo {
            id: info.id.to_string(),
            name: info.name,
            kinds: info.kinds.into_iter().map(wire_kind).collect(),
            sorts: info.sorts.into_iter().map(wire_sort).collect(),
            environment: info.environment,
            key: info.key.map(key_status),
        })
        .collect())
}

async fn search(
    ctx: Ctx,
    _: SearchCatalog,
    query: SearchQuery,
) -> Result<Paginated<Project>, ApiError> {
    let query = domain::SearchQuery {
        provider: provider(&query.provider),
        kinds: query.kinds.into_iter().map(domain_kind).collect(),
        text: query.text,
        target: target(query.target),
        sort: domain_sort(query.sort),
        categories: query.categories,
        environment: query.environment.map(|environment| match environment {
            Environment::Client => domain::Environment::Client,
            Environment::Server => domain::Environment::Server,
        }),
        page: query.page,
    };
    Ok(ctx.state.content().search(&query).await?.map(project))
}

async fn categories(
    ctx: Ctx,
    ListCategories { provider: id, kind }: ListCategories,
    (): (),
) -> Result<Vec<Category>, ApiError> {
    let content = ctx.state.content();
    let found = content
        .categories(&provider(&id), domain_kind(kind))
        .await?;
    Ok(found
        .into_iter()
        .map(|category| Category {
            id: category.id,
            name: category.name,
            group: category.group,
        })
        .collect())
}

async fn details(
    ctx: Ctx,
    GetProject {
        provider: id,
        project,
    }: GetProject,
    (): (),
) -> Result<ProjectDetails, ApiError> {
    let content = ctx.state.content();
    let details = content.details(&provider(&id), &project).await?;
    Ok(ProjectDetails {
        body: details.body,
        format: match details.format {
            domain::BodyFormat::Markdown => BodyFormat::Markdown,
            domain::BodyFormat::Html => BodyFormat::Html,
        },
        source_url: details.source_url,
        issues_url: details.issues_url,
        wiki_url: details.wiki_url,
        discord_url: details.discord_url,
        categories: details.categories,
        followers: details.followers,
        updated: details.updated,
        license: details.license,
    })
}

async fn versions(
    ctx: Ctx,
    _: ListProjectVersions,
    query: VersionQuery,
) -> Result<Vec<ProjectVersion>, ApiError> {
    let found = ctx
        .state
        .content()
        .versions(
            &provider(&query.provider),
            &query.project_id,
            domain_kind(query.kind),
            &target(query.target),
        )
        .await?;
    Ok(found
        .into_iter()
        .map(|version| ProjectVersion {
            provider: version.provider.to_string(),
            project_id: version.project_id,
            id: version.id,
            number: version.number,
            channel: match version.channel {
                domain::Channel::Release => Channel::Release,
                domain::Channel::Beta => Channel::Beta,
                domain::Channel::Alpha => Channel::Alpha,
            },
            published: version.published,
            game_versions: version.game_versions,
            loaders: version.loaders,
            file: version_file(version.file),
            server_pack: version.server_pack.map(version_file),
        })
        .collect())
}

async fn set_key(
    ctx: Ctx,
    SetProviderKey { provider: id }: SetProviderKey,
    ProviderKey { key }: ProviderKey,
) -> Result<KeyStatus, ApiError> {
    let content = ctx.state.content();
    let status = content.set_key(&provider(&id), Some(&key)).await?;
    Ok(key_status(status))
}

async fn remove_key(
    ctx: Ctx,
    RemoveProviderKey { provider: id }: RemoveProviderKey,
    (): (),
) -> Result<KeyStatus, ApiError> {
    let status = ctx.state.content().set_key(&provider(&id), None).await?;
    Ok(key_status(status))
}

fn target(target: ContentTarget) -> domain::Target {
    domain::Target::accepting(target.game_version, target.loaders)
}

fn key_status(status: domain::KeyStatus) -> KeyStatus {
    KeyStatus {
        built_in: status.built_in,
        custom: status.custom,
        url: status.url,
    }
}

fn version_file(file: domain::VersionFile) -> VersionFile {
    VersionFile {
        name: file.name,
        url: file.url,
        size: file.size,
        sha1: file.sha1,
    }
}

fn wire_sort(sort: domain::Sort) -> Sort {
    match sort {
        domain::Sort::Relevance => Sort::Relevance,
        domain::Sort::Downloads => Sort::Downloads,
        domain::Sort::Follows => Sort::Follows,
        domain::Sort::Newest => Sort::Newest,
        domain::Sort::Updated => Sort::Updated,
    }
}

fn domain_sort(sort: Sort) -> domain::Sort {
    match sort {
        Sort::Relevance => domain::Sort::Relevance,
        Sort::Downloads => domain::Sort::Downloads,
        Sort::Follows => domain::Sort::Follows,
        Sort::Newest => domain::Sort::Newest,
        Sort::Updated => domain::Sort::Updated,
    }
}
