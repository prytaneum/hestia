use api::clients::{ListClients, PairedClient, RevokeClient};

use crate::ApiError;
use crate::http::{Access, Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes.add(Access::Local, list).add(Access::Local, revoke);
}

async fn list(ctx: Ctx, _: ListClients, (): ()) -> Result<Vec<PairedClient>, ApiError> {
    Ok(ctx.state.remote()?.clients().list())
}

async fn revoke(ctx: Ctx, RevokeClient { id }: RevokeClient, (): ()) -> Result<(), ApiError> {
    let client = ctx
        .state
        .remote()?
        .clients()
        .remove(&id)?
        .ok_or(ApiError::UnknownClient(id))?;
    tracing::info!(id = %client.id, name = %client.name, "revoked a client");
    Ok(())
}
