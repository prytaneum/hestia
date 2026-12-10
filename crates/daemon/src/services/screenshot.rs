//! The screenshots across every instance that shares them.

use proto::instance::{ScreenshotDelete, ScreenshotList, ScreenshotListResult};

use super::guards::{instance_for, instance_id_if_named, Intent};
use crate::router::Channels;

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<ScreenshotList, _, _>(|p, ctx| async move {
        let instance = instance_id_if_named(&ctx, &p.instance, Intent::Read)?;
        let screenshots = ctx
            .runtime
            .engine()
            .screenshots(&instance)
            .map_err(engine::error_info)?;
        Ok(ScreenshotListResult { screenshots })
    });

    on.handle::<ScreenshotDelete, _, _>(|p, ctx| async move {
        let record = instance_for(&ctx, &p.instance, Intent::Idle)?;
        ctx.runtime
            .engine()
            .delete_screenshot(&record.id, &p.file)
            .map_err(engine::error_info)?;
        let screenshots = ctx
            .runtime
            .engine()
            .screenshots("")
            .map_err(engine::error_info)?;
        Ok(ScreenshotListResult { screenshots })
    });
}
