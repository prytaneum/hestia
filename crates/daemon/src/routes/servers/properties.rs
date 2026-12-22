use std::collections::BTreeMap;

use api::servers::{GetProperties, Property, UpdateProperties};
use minecraft::server as domain;

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes.add(Access::Paired, list).add(Access::Paired, update);
}

async fn list(
    ctx: Ctx,
    GetProperties { server }: GetProperties,
    (): (),
) -> Result<Vec<Property>, ApiError> {
    let properties = ctx.state.servers().properties(&server).await?;
    Ok(properties.into_iter().map(wire).collect())
}

async fn update(
    ctx: Ctx,
    UpdateProperties { server }: UpdateProperties,
    changes: BTreeMap<String, Option<String>>,
) -> Result<Vec<Property>, ApiError> {
    let properties = ctx.state.servers().set_properties(&server, changes).await?;
    Ok(properties.into_iter().map(wire).collect())
}

fn wire(property: domain::Property) -> Property {
    Property {
        key: property.key,
        value: property.value,
        managed: property.managed,
    }
}
