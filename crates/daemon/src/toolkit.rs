use std::path::PathBuf;
use std::sync::Arc;

use common::download::Downloader;
use minecraft::content::{Content, ContentPaths, KeyStore};
use minecraft::game::GamePaths;
use minecraft::java::{JavaPaths, ManagedJava};
use minecraft::loader::Loaders;
use minecraft::process::Direct;
use minecraft::server::shim::Shims;
use minecraft::server::{JvmToolkit, ServerToolkit};
use storage::Layout;

use crate::DaemonError;
use crate::config::SHIM;

const DOWNLOAD_CONCURRENCY: usize = 16;
const GAME_CACHE: &str = "minecraft";
const JAVA_CACHE: &str = "java";
const CONTENT_CACHE: &str = "content";
const CURSEFORGE_KEY: &str = "curseforge.key";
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
            staging: staging.clone(),
        },
    );
    let content = Content::new(
        KeyStore::File(home.daemon().join(CURSEFORGE_KEY)),
        http.clone(),
        downloader.clone(),
        ContentPaths {
            cache: home.cache().join(CONTENT_CACHE),
            staging,
        },
    );
    Ok(ServerToolkit {
        jvm: JvmToolkit {
            loaders: Loaders::new(http.clone(), paths.clone()),
            http,
            downloader,
            java,
            paths,
            runner: Arc::new(Direct),
        },
        shims: Shims {
            program: std::env::current_exe().map_err(DaemonError::io("hestiad"))?,
            argument: SHIM,
            records: home.daemon().join(SHIM_RECORDS),
        },
        content: Arc::new(content),
    })
}
