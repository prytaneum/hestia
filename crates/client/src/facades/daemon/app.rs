use crate::{IpcError, Session};

pub struct App<'a> {
    pub(crate) session: &'a Session,
}

impl App<'_> {
    pub async fn info(&self) -> Result<proto::daemon::AppInfoResult, IpcError> {
        self.session
            .call::<proto::daemon::AppInfo>(&proto::Empty {})
            .await
    }

    pub async fn ping(&self) -> Result<proto::daemon::PingResult, IpcError> {
        self.session
            .call::<proto::daemon::Ping>(&proto::Empty {})
            .await
    }
}
