use proto::plugin::PluginUiConsole;
use proto::Empty;

use crate::runtime::Channels;

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<PluginUiConsole, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .ui_console(&p.plugin, p.level, &p.text);
        Ok(Empty {})
    });
}
