use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::hash::{HashKind, HashedFile};
use super::identity::recognized;
use super::provider::{ProviderId, VersionFile};
use super::{Content, ContentError};

#[derive(Debug, Clone)]
pub struct DownloadLink {
    pub url: String,
    pub size: u64,
    pub sha1: String,
    pub sha512: String,
}

impl Content {
    pub async fn download_links(
        &self,
        root: &Path,
        paths: &[PathBuf],
        provider: &ProviderId,
    ) -> Result<HashMap<PathBuf, DownloadLink>, ContentError> {
        let mut files = Vec::with_capacity(paths.len());
        for path in paths {
            files.push(HashedFile::read(root.join(path)).await?);
        }
        let provider = self.providers.ready(provider).await?;
        let mut found: HashMap<String, VersionFile> = recognized(provider, &files)
            .await?
            .into_iter()
            .map(|(sha1, version)| (sha1, version.file))
            .collect();
        let mut links = HashMap::new();
        for (path, file) in paths.iter().zip(files) {
            let Some(remote) = found.remove(&file.sha1) else {
                continue;
            };
            if remote.sha1() != Some(file.sha1.as_str()) {
                continue;
            }
            if let Some(url) = remote.url {
                links.insert(
                    path.clone(),
                    DownloadLink {
                        url,
                        size: remote.size,
                        sha512: file.hash(HashKind::Sha512).await?,
                        sha1: file.sha1,
                    },
                );
            }
        }
        Ok(links)
    }
}
