use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use anyhow::{bail, ensure, Context, Result};
use async_trait::async_trait;
use kernel::content::PackDecl;
use kernel::jvm::{self, JvmError};
use kernel::vetting::Policy;
use kernel::Provider;
use minecraft::loaders::Loaders;
use proto::error::ErrorInfo;
use proto::provider::pack::{PackInfo, PackMember, PackRead, PackWritten, WriteQuery};
use proto::warning::WarningInfo;

use crate::archive::Reader;
use crate::config::jvm::{JVM_ARGS_KEY, MEMORY_KEY};
use crate::content::pack::is_safe_path;
use crate::game::materialize;
use crate::transfer::{PackProvider, Vetted};

const MEMBER_LIMIT: usize = 4 * 1024 * 1024;
const MEMBER_COUNT: usize = 1024;
const TOTAL_LIMIT: usize = 32 * 1024 * 1024;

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
        let mut found = Vec::new();
        let mut total = 0;
        for name in reader.names() {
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
            ensure!(found.len() < MEMBER_COUNT, Declared::TooMany);
            let bytes = reader.read_capped(&name, MEMBER_LIMIT)?;
            total += bytes.len();
            ensure!(total <= TOTAL_LIMIT, Declared::TooLarge);
            found.push(PackMember {
                path: relative.to_owned(),
                text: String::from_utf8_lossy(&bytes).into_owned(),
            });
        }
        Ok(found)
    }
}

#[derive(Debug, thiserror::Error)]
enum Declared {
    #[error("the archive holds more than {MEMBER_COUNT} members the format declared")]
    TooMany,
    #[error("the members the format declared add up to more than {TOTAL_LIMIT} bytes")]
    TooLarge,
}

/// The shallowest directory holding a member for every pattern. One pass over the names, each
/// name tried at each of its own prefixes, so a large archive costs no more than its size.
fn shallowest_root(patterns: &[String], names: &[String]) -> Option<String> {
    if patterns.is_empty() {
        return None;
    }
    let mut found: HashMap<&str, HashSet<usize>> = HashMap::new();
    for name in names {
        let cuts = std::iter::once(0).chain(name.match_indices('/').map(|(at, _)| at + 1));
        for cut in cuts {
            let (root, relative) = name.split_at(cut);
            for (index, pattern) in patterns.iter().enumerate() {
                if matches(pattern, relative) {
                    found.entry(root).or_default().insert(index);
                }
            }
        }
    }
    found
        .into_iter()
        .filter(|(_, hit)| hit.len() == patterns.len())
        .map(|(root, _)| root)
        .min_by_key(|root| (root.matches('/').count(), *root))
        .map(str::to_owned)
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
        materialize::validate_filename(&file.artifact.filename)
            .with_context(|| format!("the pack file '{}' has no usable name", file.path))?;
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
    vet_jvm(pack, &mut read, &mut warnings);
    Ok(Vetted { read, warnings })
}

/// A pack's own JVM settings obey the allowlist a plugin hook's do; what fails it is dropped.
fn vet_jvm(pack: &str, read: &mut PackRead, warnings: &mut Vec<WarningInfo>) {
    let mut dropped = |setting: &str, error: JvmError| {
        warnings.push(WarningInfo::PackSettingDropped {
            pack: pack.to_owned(),
            setting: setting.to_owned(),
            detail: error.to_string(),
        });
    };
    if let Some(memory) = read.memory.take() {
        match jvm::vet(&format!("-Xmx{memory}")) {
            Ok(_) => read.memory = Some(memory),
            Err(error) => dropped(MEMORY_KEY, error),
        }
    }
    if let Some(args) = read.jvm_args.take() {
        let mut kept = Vec::new();
        for token in args.split_whitespace() {
            match jvm::vet(token) {
                Ok(token) => kept.push(token),
                Err(error) => dropped(JVM_ARGS_KEY, error),
            }
        }
        read.jvm_args = (!kept.is_empty()).then(|| kept.join(" "));
    }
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
        shallowest_root(&self.info.members, names)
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

#[cfg(test)]
mod tests {
    use proto::provider::pack::{PackCopy, PoolItem};

    use super::*;

    #[test]
    fn a_written_archive_names_only_members_and_copies_inside_itself() {
        let query = WriteQuery {
            files: vec!["config/a.toml".into()],
            content: vec![PoolItem {
                path: "mods/a.jar".into(),
                ..PoolItem::default()
            }],
            ..WriteQuery::default()
        };
        let written = |members: Vec<PackMember>, copies: Vec<PackCopy>| PackWritten {
            members,
            copies,
            warnings: Vec::new(),
        };
        let member = |path: &str, text: String| PackMember {
            path: path.into(),
            text,
        };
        let copy = |entry: &str, archive: &str| PackCopy {
            entry_path: entry.into(),
            archive_path: archive.into(),
        };
        assert!(vet_written(
            &written(
                vec![member("pack.json", "{}".into())],
                vec![copy("mods/a.jar", "overrides/mods/a.jar")]
            ),
            &query
        )
        .is_ok());
        for refused in [
            written(vec![member("../pack.json", String::new())], vec![]),
            written(
                vec![member("pack.json", "x".repeat(MEMBER_LIMIT + 1))],
                vec![],
            ),
            written(vec![], vec![copy("mods/a.jar", "../a.jar")]),
            written(vec![], vec![copy("mods/other.jar", "overrides/other.jar")]),
        ] {
            assert!(vet_written(&refused, &query).is_err());
        }
    }

    #[test]
    fn a_pack_root_is_the_shallowest_directory_holding_every_declared_member() {
        let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let patterns = names(&["pack.json", "extras/*.txt"]);
        assert_eq!(
            shallowest_root(
                &patterns,
                &names(&[
                    "inner/pack.json",
                    "inner/extras/a.txt",
                    "pack.json",
                    "extras/b.txt"
                ])
            )
            .as_deref(),
            Some("")
        );
        assert_eq!(
            shallowest_root(
                &patterns,
                &names(&["wrap/pack.json", "wrap/extras/a.txt", "other/pack.json"])
            )
            .as_deref(),
            Some("wrap/")
        );
        assert_eq!(shallowest_root(&patterns, &names(&["pack.json"])), None);
        assert_eq!(shallowest_root(&[], &names(&["pack.json"])), None);
    }
}
