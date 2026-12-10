//! The machine the daemon runs on.

use proto::daemon::HostInfo;
use proto::Empty;

use crate::router::Channels;

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<HostInfo, _, _>(|_: Empty, _ctx| async move { Ok(engine::machine::info()) });
}
