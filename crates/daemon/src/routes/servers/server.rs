use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};

use api::servers::{
    CreateServer, DuplicateServer, FoundContent, FoundPort, FoundServer, GameVersion,
    GameVersionKind, GetServer, GetServerIcon, GetSoftwareUpdate, IconDesign, ImportServer,
    InspectServer, JavaVersions, ListJavaVersions, ListServers, ListSoftware,
    ListSoftwareGameVersions, ListSoftwareVersions, NewServer, RemoveServer, RemoveServerIcon,
    Server, ServerCopy, ServerIcon, ServerSample, ServerStatus, ServerUpdate, SetServerIcon,
    Software, SoftwareVersion, UpdateServer,
};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use common::pagination::Paginated;
use minecraft::loader::VersionKind;
use minecraft::server as domain;
use tokio::io::AsyncRead;

use super::content::wire_kind;
use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

const PNG_URL: &str = "data:image/png;base64,";

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, create)
        .add(Access::Paired, inspect)
        .upload(Access::Paired, import)
        .add(Access::Paired, duplicate)
        .add(Access::Paired, get)
        .add(Access::Paired, update)
        .add(Access::Paired, remove)
        .add(Access::Paired, software)
        .add(Access::Paired, game_versions)
        .add(Access::Paired, versions)
        .add(Access::Paired, software_update)
        .add(Access::Paired, java_versions)
        .add(Access::Paired, get_icon)
        .add(Access::Paired, remove_icon)
        .upload(Access::Paired, set_icon);
}

async fn list(
    ctx: Ctx,
    ListServers(page): ListServers,
    (): (),
) -> Result<Paginated<Server>, ApiError> {
    Ok(ctx.state.servers().list(page).await?.map(wire))
}

async fn create(ctx: Ctx, _: CreateServer, new: NewServer) -> Result<Server, ApiError> {
    let server = ctx
        .state
        .servers()
        .create(domain::NewServer {
            name: new.name,
            software: new.software,
            software_version: new.software_version,
            game_version: new.game_version,
            ports: ports(new.ports),
            memory_max: new.memory_max.map(NonZeroU32::get),
            jvm_args: new.jvm_args,
            eula: new.eula,
        })
        .await?;
    Ok(wire(server))
}

async fn inspect(
    ctx: Ctx,
    _: InspectServer,
    ServerSample { files, contents }: ServerSample,
) -> Result<FoundServer, ApiError> {
    let sample = domain::Sample { files, contents };
    let found = ctx.state.servers().inspect(&sample).await?;
    Ok(FoundServer {
        software: found.software,
        replaces: found.replaces,
        software_version: found.software_version,
        game_version: found.game_version,
        port: found.port.map(|found| FoundPort {
            port: found.port,
            taken_by: found.holder.map(|holder| holder.server),
        }),
        worlds: found.worlds,
        content: found
            .content
            .into_iter()
            .map(|(kind, count)| FoundContent {
                kind: wire_kind(kind),
                count: u32::try_from(count).unwrap_or(u32::MAX),
            })
            .collect(),
    })
}

async fn import(
    ctx: Ctx,
    new: ImportServer,
    file: impl AsyncRead + Send + Unpin + 'static,
) -> Result<Server, ApiError> {
    let imported = domain::ImportedServer {
        name: new.name,
        software: new.software,
        software_version: new.software_version,
        game_version: new.game_version,
        port: new.port.map(NonZeroU16::get),
        memory_max: new.memory_max.map(NonZeroU32::get),
        eula: new.eula,
        root: new.root.into(),
        size: new.size,
    };
    Ok(wire(
        ctx.state.servers().import_server(imported, file).await?,
    ))
}

async fn duplicate(
    ctx: Ctx,
    DuplicateServer { server }: DuplicateServer,
    ServerCopy { name, tasks }: ServerCopy,
) -> Result<Server, ApiError> {
    let servers = ctx.state.servers();
    Ok(wire(servers.duplicate(&server, &name, tasks).await?))
}

async fn get(ctx: Ctx, GetServer { server }: GetServer, (): ()) -> Result<Server, ApiError> {
    Ok(wire(ctx.state.servers().get(&server).await?))
}

async fn update(
    ctx: Ctx,
    UpdateServer { server }: UpdateServer,
    update: ServerUpdate,
) -> Result<Server, ApiError> {
    let server = ctx
        .state
        .servers()
        .update(
            &server,
            domain::ServerUpdate {
                name: update.name,
                software: update.software,
                game_version: update.game_version,
                software_version: update.software_version,
                ports: ports(update.ports),
                memory_max: update.memory_max.map(NonZeroU32::get),
                jvm_args: update.jvm_args,
                java: update.java.map(|java| java.map(NonZeroU32::get)),
                restart_on_crash: update.restart_on_crash,
            },
        )
        .await?;
    Ok(wire(server))
}

async fn remove(
    ctx: Ctx,
    RemoveServer { server, backups }: RemoveServer,
    (): (),
) -> Result<(), ApiError> {
    Ok(ctx.state.servers().remove(&server, backups).await?)
}

async fn software(ctx: Ctx, _: ListSoftware, (): ()) -> Result<Vec<Software>, ApiError> {
    let software = ctx.state.servers().software();
    Ok(software
        .into_iter()
        .map(|software| Software {
            id: software.id,
            name: software.name,
            root_file: software.root_file.to_owned(),
            evidence: software
                .evidence
                .iter()
                .map(|&file| file.to_owned())
                .collect(),
            content: software.content.iter().copied().map(wire_kind).collect(),
            loaders: software.loaders.iter().map(|&id| id.to_owned()).collect(),
        })
        .collect())
}

async fn game_versions(
    ctx: Ctx,
    ListSoftwareGameVersions { software }: ListSoftwareGameVersions,
    (): (),
) -> Result<Vec<GameVersion>, ApiError> {
    let versions = ctx
        .state
        .servers()
        .software_game_versions(&software)
        .await?;
    Ok(versions
        .into_iter()
        .map(|version| GameVersion {
            id: version.id,
            kind: version_kind(version.kind),
            released: version.released,
        })
        .collect())
}

async fn versions(
    ctx: Ctx,
    ListSoftwareVersions {
        software,
        game_version,
    }: ListSoftwareVersions,
    (): (),
) -> Result<Vec<SoftwareVersion>, ApiError> {
    let servers = ctx.state.servers();
    let versions = servers.software_versions(&software, &game_version).await?;
    Ok(versions.into_iter().map(software_version).collect())
}

async fn software_update(
    ctx: Ctx,
    GetSoftwareUpdate { server }: GetSoftwareUpdate,
    (): (),
) -> Result<Option<SoftwareVersion>, ApiError> {
    let update = ctx.state.servers().software_update(&server).await?;
    Ok(update.map(software_version))
}

async fn java_versions(
    ctx: Ctx,
    ListJavaVersions { server }: ListJavaVersions,
    (): (),
) -> Result<Option<JavaVersions>, ApiError> {
    let versions = ctx.state.servers().java_versions(&server).await?;
    Ok(versions.map(|versions| JavaVersions {
        required: versions.required,
        available: versions.available,
    }))
}

async fn get_icon(
    ctx: Ctx,
    GetServerIcon { server }: GetServerIcon,
    (): (),
) -> Result<Option<String>, ApiError> {
    let image = ctx.state.servers().icon_image(&server).await?;
    Ok(image.map(|png| format!("{PNG_URL}{}", STANDARD.encode(png))))
}

async fn set_icon(
    ctx: Ctx,
    SetServerIcon {
        server,
        background,
        symbol,
    }: SetServerIcon,
    image: impl AsyncRead + Send + Unpin,
) -> Result<Server, ApiError> {
    let design = background
        .zip(symbol)
        .map(|(background, symbol)| domain::IconDesign { background, symbol });
    let servers = ctx.state.servers();
    Ok(wire(servers.set_icon(&server, design, image).await?))
}

async fn remove_icon(
    ctx: Ctx,
    RemoveServerIcon { server }: RemoveServerIcon,
    (): (),
) -> Result<Server, ApiError> {
    Ok(wire(ctx.state.servers().remove_icon(&server).await?))
}

fn software_version(version: domain::SoftwareVersion) -> SoftwareVersion {
    SoftwareVersion {
        id: version.id,
        stable: version.stable,
    }
}

fn version_kind(kind: VersionKind) -> GameVersionKind {
    match kind {
        VersionKind::Release => GameVersionKind::Release,
        VersionKind::Snapshot => GameVersionKind::Snapshot,
        VersionKind::OldBeta => GameVersionKind::OldBeta,
        VersionKind::OldAlpha => GameVersionKind::OldAlpha,
        VersionKind::Other => GameVersionKind::Other,
    }
}

pub fn ports(ports: BTreeMap<String, NonZeroU16>) -> domain::Ports {
    ports
        .into_iter()
        .map(|(name, port)| (name, port.get()))
        .collect()
}

pub fn wire(server: domain::Server) -> Server {
    Server {
        id: server.id,
        name: server.name,
        software: server.software,
        software_version: server.software_version,
        game_version: server.game_version,
        ports: server.ports,
        memory_max: server.memory_max,
        jvm_args: server.jvm_args,
        java: server.java,
        restart_on_crash: server.restart_on_crash,
        icon: server.icon.map(icon),
        created_at: server.created_at,
        status: status(server.status),
    }
}

fn icon(icon: domain::ServerIcon) -> ServerIcon {
    match icon {
        domain::ServerIcon::Generated(design) => ServerIcon::Generated(IconDesign {
            background: design.background,
            symbol: design.symbol,
        }),
        domain::ServerIcon::Image { key } => ServerIcon::Image { key },
    }
}

pub fn status(status: domain::ServerStatus) -> ServerStatus {
    match status {
        domain::ServerStatus::Stopped => ServerStatus::Stopped,
        domain::ServerStatus::Resolving => ServerStatus::Resolving,
        domain::ServerStatus::Copying { done, total } => ServerStatus::Copying { done, total },
        domain::ServerStatus::Java { done, total } => ServerStatus::Java { done, total },
        domain::ServerStatus::Downloading { done, total } => {
            ServerStatus::Downloading { done, total }
        }
        domain::ServerStatus::Processing => ServerStatus::Processing,
        domain::ServerStatus::Starting => ServerStatus::Starting,
        domain::ServerStatus::Running => ServerStatus::Running,
        domain::ServerStatus::Stopping => ServerStatus::Stopping,
        domain::ServerStatus::Failed { error } => ServerStatus::Failed { error },
    }
}
