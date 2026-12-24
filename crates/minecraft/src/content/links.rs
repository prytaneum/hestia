use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::files::hash_file;
use super::provider::{ProviderId, VersionFile};
use super::{Content, ContentError};

impl Content {
    pub async fn download_links(
        &self,
        root: &Path,
        paths: &[PathBuf],
        provider: &ProviderId,
    ) -> Result<HashMap<PathBuf, VersionFile>, ContentError> {
        let mut hashed = Vec::with_capacity(paths.len());
        for path in paths {
            hashed.push((path, hash_file(&root.join(path)).await?));
        }
        let provider = self.providers.ready(provider).await?;
        let mut found: HashMap<String, VersionFile> = provider
            .identify(
                &hashed
                    .iter()
                    .map(|(_, hashes)| hashes.clone())
                    .collect::<Vec<_>>(),
            )
            .await?
            .into_iter()
            .map(|(sha1, version)| (sha1, version.file))
            .collect();
        Ok(hashed
            .into_iter()
            .filter_map(|(path, hashes)| {
                let file = found.remove(&hashes.sha1)?;
                (file.sha1.as_deref() == Some(hashes.sha1.as_str())
                    && file.url.is_some()
                    && file.sha512.is_some())
                .then(|| (path.clone(), file))
            })
            .collect())
    }
}
