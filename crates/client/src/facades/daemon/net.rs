use crate::{IpcError, Session};

pub struct Net<'a> {
    pub(crate) session: &'a Session,
}

impl Net<'_> {
    /// Whether the daemon can currently reach upstream. Front-ends read this
    /// once and follow the `net.state` topic rather than inferring it from a
    /// failed call.
    pub async fn status(&self) -> Result<proto::daemon::NetworkStatus, IpcError> {
        self.session
            .call::<proto::daemon::NetStatus>(&proto::Empty {})
            .await
    }
}
