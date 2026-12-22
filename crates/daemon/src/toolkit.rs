use std::path::PathBuf;

use common::download::Downloader;
use minecraft::game::GamePaths;
use minecraft::java::{JavaPaths, ManagedJava};
use minecraft::loader::Loaders;
use minecraft::server::ServerToolkit;
use minecraft::server::shim::Shims;
use storage::Layout;

use crate::DaemonError;
use crate::config::SHIM;

const DOWNLOAD_CONCURRENCY: usize = 16;
const GAME_CACHE: &str = "minecraft";
const JAVA_CACHE: &str = "java";
const SHIM_RECORDS: &str = "shims";

pub fn toolkit(home: &Layout, staging: PathBuf) -> Result<ServerToolkit, DaemonError> {
    let http = common::http::client()?;
    let downloader = Downloader::new(http.clone(), DOWNLOAD_CONCURRENCY);
    let meta = home.meta();
    let paths = GamePaths {
        versions: meta.versions(),
        libraries: meta.libraries(),
        assets: meta.assets(),
        natives: meta.natives(),
        cache: home.cache().join(GAME_CACHE),
        staging: staging.clone(),
    };
    let java = ManagedJava::new(
        http.clone(),
        downloader.clone(),
        JavaPaths {
            root: home.java(),
            cache: home.cache().join(JAVA_CACHE),
            staging,
        },
    );
    Ok(ServerToolkit {
        loaders: Loaders::new(http, paths.clone()),
        java,
        downloader,
        paths,
        shims: Shims {
            program: std::env::current_exe().map_err(DaemonError::io("hestiad"))?,
            argument: SHIM,
            records: home.daemon().join(SHIM_RECORDS),
        },
    })
}
