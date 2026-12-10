//! Network reachability.

use proto::daemon::NetStatus;
use proto::Empty;

use crate::router::Channels;

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<NetStatus, _, _>(|_: Empty, ctx| async move {
        Ok(ctx.runtime.engine().network().status())
    });
}
