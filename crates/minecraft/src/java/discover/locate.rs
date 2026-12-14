use std::path::{Path, PathBuf};

const JAVA: &str = if cfg!(windows) { "java.exe" } else { "java" };
const BIN_DIRS: &[&str] = &["bin", "Contents/Home/bin"];

pub(crate) async fn locate(dir: &Path) -> Option<PathBuf> {
    if let Some(found) = within(dir, Path::new("")).await {
        return Some(found);
    }

    let mut entries = tokio::fs::read_dir(dir).await.ok()?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        if entry.file_type().await.is_ok_and(|kind| kind.is_dir())
            && let Some(found) = within(dir, Path::new(&entry.file_name())).await
        {
            return Some(found);
        }
    }
    None
}

async fn within(root: &Path, prefix: &Path) -> Option<PathBuf> {
    for bin in BIN_DIRS {
        let relative = prefix.join(bin).join(JAVA);
        if tokio::fs::metadata(root.join(&relative))
            .await
            .is_ok_and(|metadata| metadata.is_file())
        {
            return Some(relative);
        }
    }
    None
}
