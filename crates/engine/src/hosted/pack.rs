use std::collections::HashSet;
use std::sync::Arc;

use anyhow::{bail, ensure, Result};
use async_trait::async_trait;
use kernel::content::PackDecl;
use kernel::vetting::Policy;
use kernel::Provider;
use proto::error::ErrorInfo;
use proto::provider::pack::{PackInfo, PackMember, PackRead, PackWritten, WriteQuery};
use proto::warning::WarningInfo;

use super::source::is_file_name;
use crate::content::pack::is_safe_path;
use crate::minecraft::Loaders;
use crate::transfer::archive::Reader;
use crate::transfer::{PackProvider, Vetted};

const MEMBER_LIMIT: usize = 4 * 1024 * 1024;

pub(super) struct Hosted {
    provider: Provider,
    id: String,
    info: PackInfo,
}

impl Hosted {
    pub(super) fn new(provider: Provider, decl: PackDecl) -> Self {
        Hosted {
            id: format!("{}.{}", provider.plugin(), decl.id),
            provider,
            info: decl.info,
        }
    }

    fn declared(&self, reader: &mut Reader, root: &str) -> Result<Vec<PackMember>> {
        let names = reader.names();
        let mut found = Vec::new();
        for name in names {
            let Some(relative) = name.strip_prefix(root) else {
                continue;
            };
            if !self
                .info
                .members
                .iter()
                .any(|pattern| matches(pattern, relative))
            {
                continue;
            }
            let bytes = reader.read_capped(&name, MEMBER_LIMIT)?;
            found.push(PackMember {
                path: relative.to_owned(),
                text: String::from_utf8_lossy(&bytes).into_owned(),
            });
        }
        Ok(found)
    }
}

fn matches(pattern: &str, name: &str) -> bool {
    let (pattern, name): (Vec<_>, Vec<_>) =
        (pattern.split('/').collect(), name.split('/').collect());
    pattern.len() == name.len()
        && pattern
            .iter()
            .zip(&name)
            .all(|(pattern, segment)| segment_matches(pattern, segment))
}

fn segment_matches(pattern: &str, segment: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = segment.strip_prefix(first) else {
        return false;
    };
    let mut parts = parts.peekable();
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            return rest.ends_with(part);
        }
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.is_empty()
}

fn vet_tree(trees: &[String]) -> Result<()> {
    for tree in trees {
        ensure!(
            is_safe_path(tree),
            "the override tree '{tree}' leaves the pack"
        );
    }
    Ok(())
}

fn vet_read(pack: &str, mut read: PackRead, loaders: &Loaders, id: &str) -> Result<Vetted> {
    let mut warnings = Vec::new();
    ensure!(
        read.resolve.is_none() || read.pack.files.is_empty(),
        "a pack that names a manifest to resolve names no files of its own"
    );
    for file in &mut read.pack.files {
        ensure!(
            is_safe_path(&file.path),
            "the pack file '{}' leaves the game directory",
            file.path
        );
        file.artifact.filename = file.path.rsplit('/').next().unwrap_or_default().to_owned();
        ensure!(
            is_file_name(&file.artifact.filename),
            "the pack file '{}' has no name",
            file.path
        );
        file.source.clear();
        file.project_id.clear();
        file.version_id.clear();
        file.version_number.clear();
        file.project = None;
    }
    vet_tree(&read.overrides.shared)?;
    vet_tree(&read.overrides.client)?;
    vet_tree(&read.overrides.server)?;
    if let Some(icon) = &read.icon {
        if !is_safe_path(icon) {
            warnings.push(WarningInfo::PackIconDropped {
                pack: pack.to_owned(),
                detail: format!("'{icon}' leaves the pack"),
            });
            read.icon = None;
        }
    }
    read.pack.loader = read
        .pack
        .loader
        .map(|key| loaders.flavor_of(id, &key).unwrap_or(&key).to_owned());
    Ok(Vetted { read, warnings })
}

fn vet_written(written: &PackWritten, query: &WriteQuery) -> Result<()> {
    let known: HashSet<&str> = query
        .files
        .iter()
        .map(String::as_str)
        .chain(query.content.iter().map(|item| item.path.as_str()))
        .collect();
    for member in &written.members {
        ensure!(
            is_safe_path(&member.path),
            "the member '{}' leaves the archive",
            member.path
        );
        ensure!(
            member.text.len() <= MEMBER_LIMIT,
            "the member '{}' is over {MEMBER_LIMIT} bytes",
            member.path
        );
    }
    for copy in &written.copies {
        ensure!(
            is_safe_path(&copy.archive_path),
            "the copy to '{}' leaves the archive",
            copy.archive_path
        );
        if !known.contains(copy.entry_path.as_str()) {
            bail!(
                "the copy names '{}', which the instance does not have",
                copy.entry_path
            );
        }
    }
    Ok(())
}

#[async_trait]
impl PackProvider for Hosted {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> &PackInfo {
        &self.info
    }

    fn policy(&self) -> Arc<Policy> {
        self.provider.policy()
    }

    fn root_of(&self, names: &[String]) -> Option<String> {
        if self.info.members.is_empty() {
            return None;
        }
        let mut roots: Vec<&str> = vec![""];
        roots.extend(
            names
                .iter()
                .flat_map(|name| name.match_indices('/').map(|(at, _)| &name[..=at])),
        );
        roots
            .into_iter()
            .filter(|root| {
                self.info.members.iter().all(|pattern| {
                    names
                        .iter()
                        .filter_map(|name| name.strip_prefix(root))
                        .any(|relative| matches(pattern, relative))
                })
            })
            .min_by_key(|root| root.matches('/').count())
            .map(str::to_owned)
    }

    async fn claims(&self, reader: &mut Reader, root: &str) -> bool {
        let members = match self.declared(reader, root) {
            Ok(members) => members,
            Err(error) => {
                tracing::debug!(pack = %self.id, %error, "the declared members were unreadable");
                return false;
            }
        };
        match self.provider.pack_claims(&members).await {
            Ok(claimed) => claimed,
            Err(error) => {
                tracing::warn!(pack = %self.id, %error, "a pack format could not say whether it claims an archive");
                false
            }
        }
    }

    async fn read(&self, reader: &mut Reader, root: &str, loaders: &Loaders) -> Result<Vetted> {
        let members = self.declared(reader, root)?;
        let read = self
            .provider
            .pack_read(&members)
            .await
            .map_err(ErrorInfo::from)?;
        vet_read(&self.info.name, read, loaders, &self.id)
    }

    async fn write(&self, query: &WriteQuery) -> Result<PackWritten> {
        let written = self
            .provider
            .pack_write(query)
            .await
            .map_err(ErrorInfo::from)?;
        vet_written(&written, query)?;
        Ok(written)
    }
}
