use api::clients::{ListClients, PairedClient, RevokeClient};
use common::pagination::Paginated;

use crate::error::{ApiError, RequestError};
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes.add(Access::Local, list).add(Access::Local, revoke);
}

async fn list(
    ctx: Ctx,
    ListClients(page): ListClients,
    (): (),
) -> Result<Paginated<PairedClient>, ApiError> {
    Ok(Paginated::slice(ctx.state.remote()?.clients().list(), page))
}

async fn revoke(ctx: Ctx, RevokeClient { id }: RevokeClient, (): ()) -> Result<(), ApiError> {
    let client = ctx
        .state
        .remote()?
        .clients()
        .remove(&id)?
        .ok_or(RequestError::UnknownClient(id))?;
    tracing::info!(id = %client.id, name = %client.name, "revoked a client");
    Ok(())
}
