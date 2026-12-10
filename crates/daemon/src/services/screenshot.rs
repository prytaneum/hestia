//! The screenshots across every instance that shares them.

use proto::instance::{
    ScreenshotDelete, ScreenshotList, ScreenshotListParams, ScreenshotListResult,
};

use crate::router::Channels;

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<ScreenshotList, _, _>(|p: ScreenshotListParams, ctx| async move {
        let screenshots = ctx
            .runtime
            .engine()
            .screenshots(&p.instance)
            .map_err(engine::error_info)?;
        Ok(ScreenshotListResult { screenshots })
    });

    on.handle::<ScreenshotDelete, _, _>(|p, ctx| async move {
        ctx.runtime
            .engine()
            .delete_screenshot(&p.instance, &p.file)
            .map_err(engine::error_info)?;
        let screenshots = ctx
            .runtime
            .engine()
            .screenshots("")
            .map_err(engine::error_info)?;
        Ok(ScreenshotListResult { screenshots })
    });
}
