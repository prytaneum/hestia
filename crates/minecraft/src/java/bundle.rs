use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use sha1::{Digest, Sha1};

use crate::core::fs;

const BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/java/libs/hestia-java.jar"));
const HASH_BYTES: usize = 6;

static FILE_NAME: LazyLock<String> = LazyLock::new(|| {
    let hash: String = Sha1::digest(BYTES)[..HASH_BYTES]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("hestia-java-{hash}.jar")
});

pub(crate) async fn install(dir: &Path) -> io::Result<PathBuf> {
    let target = dir.join(FILE_NAME.as_str());
    if tokio::fs::metadata(&target)
        .await
        .is_ok_and(|metadata| metadata.len() == BYTES.len() as u64)
    {
        return Ok(target);
    }
    fs::write_atomic(&target, BYTES).await?;
    tracing::debug!(path = %target.display(), "bundled java jar installed");
    Ok(target)
}
