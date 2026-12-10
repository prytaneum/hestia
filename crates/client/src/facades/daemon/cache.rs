use crate::{IpcError, Session};

pub struct Cache<'a> {
    pub(crate) session: &'a Session,
}

impl Cache<'_> {
    pub async fn info(&self) -> Result<proto::daemon::CacheInfoResult, IpcError> {
        self.session
            .call::<proto::daemon::CacheInfo>(&proto::Empty {})
            .await
    }

    pub async fn list(&self) -> Result<Vec<proto::daemon::CacheEntry>, IpcError> {
        self.session
            .call::<proto::daemon::CacheList>(&proto::Empty {})
            .await
    }

    pub async fn clear(&self) -> Result<proto::daemon::CacheUsage, IpcError> {
        self.session
            .call::<proto::daemon::CacheClear>(&proto::Empty {})
            .await
    }
}
