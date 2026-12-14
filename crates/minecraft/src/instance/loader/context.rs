use std::path::PathBuf;

use common::download::Downloader;
use common::http::Client;

use crate::cache::Cache;

#[derive(Clone)]
#[expect(dead_code, reason = "consumed by modded loaders")]
pub(crate) struct LoaderContext {
    pub cache: Cache,
    pub http: Client,
    pub downloader: Downloader,
    pub dir: PathBuf,
}
