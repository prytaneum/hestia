use std::sync::Arc;

use common::download::Downloader;
use common::http::Client;

use crate::game::GamePaths;
use crate::java::ManagedJava;
use crate::loader::Loaders;
use crate::process::Runner;

pub struct JvmToolkit {
    pub http: Client,
    pub downloader: Downloader,
    pub loaders: Loaders,
    pub java: ManagedJava,
    pub paths: GamePaths,
    pub runner: Arc<dyn Runner>,
}
