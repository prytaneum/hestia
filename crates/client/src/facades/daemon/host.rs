use crate::{IpcError, Session};

pub struct Host<'a> {
    pub(crate) session: &'a Session,
}

impl Host<'_> {
    pub async fn info(&self) -> Result<proto::daemon::HostInfoResult, IpcError> {
        self.session
            .call::<proto::daemon::HostInfo>(&proto::Empty {})
            .await
    }
}
