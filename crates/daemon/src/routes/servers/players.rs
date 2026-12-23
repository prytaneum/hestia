use api::players::{
    Ban, ChangePlayer, GetPlayer, ListPlayers, Location, Player, PlayerChange, PlayerDetails,
    Players, UpdateWhitelist, WhitelistUpdate,
};
use minecraft::server as domain;

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, get)
        .add(Access::Paired, change)
        .add(Access::Paired, whitelist);
}

async fn list(ctx: Ctx, ListPlayers { server }: ListPlayers, (): ()) -> Result<Players, ApiError> {
    let found = ctx.state.servers().players(&server).await?;
    Ok(Players {
        tracked: found.tracked,
        whitelist: found.whitelist,
        max: found.max,
        players: found.players.into_iter().map(player).collect(),
    })
}

async fn get(
    ctx: Ctx,
    GetPlayer { server, player }: GetPlayer,
    (): (),
) -> Result<PlayerDetails, ApiError> {
    let details = ctx.state.servers().player(&server, &player).await?;
    Ok(PlayerDetails {
        play_seconds: details.play_seconds,
        deaths: details.deaths,
        location: details
            .location
            .map(|domain::Location { dimension, x, y, z }| Location { dimension, x, y, z }),
    })
}

async fn change(
    ctx: Ctx,
    ChangePlayer { server, player }: ChangePlayer,
    change: PlayerChange,
) -> Result<(), ApiError> {
    let change = match change {
        PlayerChange::Op => domain::PlayerChange::Op,
        PlayerChange::Deop => domain::PlayerChange::Deop,
        PlayerChange::Allow => domain::PlayerChange::Allow,
        PlayerChange::Disallow => domain::PlayerChange::Disallow,
        PlayerChange::Ban { reason } => domain::PlayerChange::Ban { reason },
        PlayerChange::Pardon => domain::PlayerChange::Pardon,
        PlayerChange::Kick { reason } => domain::PlayerChange::Kick { reason },
    };
    let servers = ctx.state.servers();
    Ok(servers.change_player(&server, &player, change).await?)
}

async fn whitelist(
    ctx: Ctx,
    UpdateWhitelist { server }: UpdateWhitelist,
    WhitelistUpdate { enabled }: WhitelistUpdate,
) -> Result<(), ApiError> {
    Ok(ctx.state.servers().set_whitelist(&server, enabled).await?)
}

fn player(player: domain::Player) -> Player {
    Player {
        uuid: player.uuid,
        name: player.name,
        online_since: player.online_since,
        last_seen: player.last_seen,
        operator: player.operator,
        whitelisted: player.whitelisted,
        ban: player.ban.map(|ban| Ban {
            reason: ban.reason,
            source: ban.source,
            expires: ban.expires,
        }),
    }
}
