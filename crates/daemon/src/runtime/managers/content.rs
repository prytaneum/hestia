use std::path::Path;

use engine::{Engine, Repin};
use kernel::Chain;
use proto::content::{ContentAddSpec, ContentDone, ContentKind};
use proto::error::{EntryKind, ErrorInfo};
use proto::job::{Job, JobSubject};
use proto::minecraft::ProvisionProgress;

use super::gate::Gate;
use super::job::{Admitted, Spec};
use crate::runtime::Claim;

/// One content install or update for one entry — what `Jobs::start_content`
/// runs off-thread. The side is a field, not a second copy of every verb.
pub enum ContentJob {
    Add {
        entry: Entry,
        spec: ContentAddSpec,
    },
    /// `items` empty updates every platform-sourced item of the kind; a `path`
    /// updates the one named local item from that file.
    Update {
        entry: Entry,
        kind: ContentKind,
        items: Vec<String>,
        path: String,
    },
    /// Move every item auto-update may touch to its newest version.
    AutoUpdate {
        entry: Entry,
    },
    /// Re-pin one item to a specific published version.
    SetVersion {
        entry: Entry,
        kind: ContentKind,
        item: String,
        version: String,
        source: String,
    },
}

/// Which entry a job is for, owned — the job outlives the request that asked
/// for it, so it cannot borrow the reference.
pub struct Entry {
    pub kind: EntryKind,
    pub id: String,
    pub name: String,
}

impl From<engine::ServerRecord> for Entry {
    fn from(record: engine::ServerRecord) -> Self {
        Entry {
            kind: EntryKind::Server,
            id: record.id,
            name: record.name,
        }
    }
}

impl From<engine::InstanceRecord> for Entry {
    fn from(record: engine::InstanceRecord) -> Self {
        Entry {
            kind: EntryKind::Instance,
            id: record.id,
            name: record.name,
        }
    }
}

impl Entry {
    pub fn subject(&self) -> Option<JobSubject> {
        Spec::subject(self.kind, &self.id)
    }

    pub fn entry_ref(&self) -> engine::EntryRef<'_> {
        match self.kind {
            EntryKind::Server => engine::EntryRef::Server(&self.id),
            EntryKind::Instance => engine::EntryRef::Instance(&self.id),
        }
    }
}

impl ContentJob {
    fn entry(&self) -> &Entry {
        match self {
            ContentJob::Add { entry, .. }
            | ContentJob::Update { entry, .. }
            | ContentJob::AutoUpdate { entry }
            | ContentJob::SetVersion { entry, .. } => entry,
        }
    }

    fn id_prefix(&self) -> &'static str {
        match self {
            ContentJob::Add { entry, .. } => match entry.kind {
                EntryKind::Server => "server-content-add",
                EntryKind::Instance => "instance-content-add",
            },
            ContentJob::Update { entry, .. } | ContentJob::AutoUpdate { entry } => {
                match entry.kind {
                    EntryKind::Server => "server-content-update",
                    EntryKind::Instance => "instance-content-update",
                }
            }
            ContentJob::SetVersion { entry, .. } => match entry.kind {
                EntryKind::Server => "server-content-set-version",
                EntryKind::Instance => "instance-content-set-version",
            },
        }
    }

    async fn run(
        self,
        engine: &Engine,
        on_progress: &engine::Job<'_>,
    ) -> anyhow::Result<ContentDone> {
        match self {
            ContentJob::Add { entry, spec } => {
                engine
                    .add_entry_content(entry.entry_ref(), &spec, on_progress)
                    .await
            }
            ContentJob::Update {
                entry,
                kind,
                items,
                path,
            } => match items.first() {
                Some(item) if !path.is_empty() => {
                    engine
                        .update_entry_content_from_file(
                            entry.entry_ref(),
                            kind,
                            item,
                            Path::new(&path),
                            on_progress,
                        )
                        .await
                }
                _ => {
                    engine
                        .update_entry_content(entry.entry_ref(), kind, &items, on_progress)
                        .await
                }
            },
            ContentJob::AutoUpdate { entry } => {
                engine
                    .auto_update_entry(entry.entry_ref(), on_progress)
                    .await
            }
            ContentJob::SetVersion {
                entry,
                kind,
                item,
                version,
                source,
            } => {
                engine
                    .set_entry_content_version(
                        entry.entry_ref(),
                        kind,
                        Repin {
                            item: &item,
                            version: &version,
                            source: &source,
                        },
                        on_progress,
                    )
                    .await
            }
        }
    }
}

fn vetoed(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<ErrorInfo>(),
        Some(ErrorInfo::HookVetoed { .. })
    )
}

impl Admitted<'_> {
    /// Start an install/update job off-thread, holding the entry's claim until
    /// it settles. `chain` is the caller's: a person's is empty.
    pub fn start_content<C>(
        &self,
        job: ContentJob,
        id: String,
        claim: Claim,
        chain: Chain,
    ) -> String
    where
        C: Job<Progress = ProvisionProgress, Done = ContentDone>,
    {
        let spec = Spec {
            id,
            prefix: job.id_prefix(),
            claim: Some(claim),
            subject: job.entry().subject(),
            admission: self.admission.clone(),
        };

        let plugins = self.plugins.clone();
        let changed = (job.entry().kind, job.entry().id.clone());
        let automatic = matches!(job, ContentJob::AutoUpdate { .. });
        self.run::<C, _>(spec, move |engine, reporter| {
            let gate = Gate::new(plugins.clone(), chain.clone());
            Box::pin(chain.scope(async move {
                let done = match job.run(engine, &reporter.job().with_gate(&gate)).await {
                    Err(e) if automatic && vetoed(&e) => ContentDone::default(),
                    outcome => outcome?,
                };
                if !done.items.is_empty() {
                    plugins.content_changed(changed.0, &changed.1);
                }
                Ok(done)
            }))
        })
    }
}
