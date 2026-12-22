use api::content::{
    CurseForgeKey, GetCurseForgeKey, KeyStatus, RemoveCurseForgeKey, SetCurseForgeKey,
};
use minecraft::content::Content;

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, get)
        .add(Access::Paired, set)
        .add(Access::Paired, remove);
}

async fn get(ctx: Ctx, _: GetCurseForgeKey, (): ()) -> Result<KeyStatus, ApiError> {
    status(ctx.state.content()).await
}

async fn set(
    ctx: Ctx,
    _: SetCurseForgeKey,
    CurseForgeKey { key }: CurseForgeKey,
) -> Result<KeyStatus, ApiError> {
    let content = ctx.state.content();
    content.set_curseforge_key(Some(&key)).await?;
    status(content).await
}

async fn remove(ctx: Ctx, _: RemoveCurseForgeKey, (): ()) -> Result<KeyStatus, ApiError> {
    let content = ctx.state.content();
    content.set_curseforge_key(None).await?;
    status(content).await
}

async fn status(content: &Content) -> Result<KeyStatus, ApiError> {
    let status = content.curseforge_key().await?;
    Ok(KeyStatus {
        built_in: status.built_in,
        custom: status.custom,
    })
}
