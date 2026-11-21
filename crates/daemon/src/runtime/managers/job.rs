//! The plumbing every job family shares: event publishing, job ids, and the
//! [`Jobs`] value each family hangs its `start_*` function off.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use ipc::protocol::Event;
use proto::error::EntryKind;
use proto::java::{JavaInstallPhase, JavaInstallProgress};
use proto::job::{Job, JobEvent, JobInfo, JobState, JobSubject};
use proto::minecraft::{ProvisionPhase, ProvisionProgress};

use crate::runtime::{Cancellations, Claim, Claims, ProcessSupervisor};

/// Below this ratio delta a progress update is dropped, matching Modrinth's
/// `emit_loading` (0.5%): a phase of thousands of tiny units (an instance's
/// assets) otherwise emits an event per unit and floods the socket.
const PROGRESS_EPSILON: f64 = 0.005;

/// A progress payload the coalescer can throttle: a phase discriminant (a
/// change forces a forward so the label switches promptly) and an overall
/// `0.0..=1.0` completion ratio.
pub(super) trait Coalescible {
    type Phase: Copy + PartialEq + Send;
    fn phase(&self) -> Self::Phase;
    fn ratio(&self) -> f64;
}

impl Coalescible for ProvisionProgress {
    type Phase = ProvisionPhase;
    fn phase(&self) -> ProvisionPhase {
        self.phase
    }
    fn ratio(&self) -> f64 {
        ProvisionProgress::ratio(self)
    }
}

impl Coalescible for JavaInstallProgress {
    type Phase = JavaInstallPhase;
    fn phase(&self) -> JavaInstallPhase {
        self.phase
    }
    fn ratio(&self) -> f64 {
        JavaInstallProgress::ratio(self)
    }
}

/// Coalesce a high-frequency progress stream so a phase made of thousands of
/// tiny units (or a per-chunk download) can't flood every subscribed front-end
/// (the desktop re-renders per event; the freeze this fixes). An update is
/// forwarded only when its phase changes, its overall ratio advances past
/// `PROGRESS_EPSILON`, or it is terminal — so the bar still lands on 100% and
/// the label still switches promptly, while the intermediate ticks are dropped.
/// Mirrors the CLI, which throttles at its render layer instead.
pub(super) fn coalesce_progress<P, F>(emit: F) -> impl Fn(&P) + Send + Sync
where
    P: Coalescible,
    F: Fn(&P) + Send + Sync,
{
    let state = Mutex::new(None::<(P::Phase, f64)>);
    move |p: &P| {
        let ratio = p.ratio();
        let mut last = state.lock().unwrap();
        let forward = match *last {
            Some((phase, sent)) => {
                phase != p.phase() || ratio >= 1.0 || (ratio - sent).abs() > PROGRESS_EPSILON
            }
            None => true,
        };
        if forward {
            *last = Some((p.phase(), ratio));
            drop(last);
            emit(p);
        }
    }
}

fn job_event<C: Job>(
    id: &str,
    subject: &Option<JobSubject>,
    state: JobState<&C::Progress, &C::Done>,
) -> Event {
    let event = JobEvent {
        id: id.to_string(),
        channel: C::CHANNEL.to_string(),
        subject: subject.clone(),
        state,
    };
    Event {
        topic: proto::job::TOPIC.to_string(),
        payload: serde_json::to_value(&event).unwrap_or_default(),
    }
}

pub(super) fn generate_id(prefix: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
    format!("{prefix}-{}-{}", std::process::id(), n)
}

/// The caller's job id, or a generated one when it left the id empty.
pub(super) fn job_id(id: String, prefix: &str) -> String {
    if id.is_empty() {
        generate_id(prefix)
    } else {
        id
    }
}

/// What a job reports through and is cancelled by. The reporter is already
/// coalesced, so a job never decides how often to publish.
pub(super) struct Reporter<'a, P> {
    publish: &'a (dyn Fn(&P) + Send + Sync),
    cancel: &'a engine::Cancel,
}

impl<'a, P> Reporter<'a, P> {
    pub(super) fn cancel(&self) -> &'a engine::Cancel {
        self.cancel
    }

    /// A progress callback that checkpoints, for an engine call whose reporter
    /// is fallible (a download stops between chunks).
    pub(super) fn checked(&self) -> impl Fn(&P) -> anyhow::Result<()> + Send + Sync + '_ {
        move |progress: &P| {
            self.cancel.check()?;
            (self.publish)(progress);
            Ok(())
        }
    }
}

impl<'a> Reporter<'a, ProvisionProgress> {
    pub(super) fn job(&self) -> engine::Job<'a> {
        engine::Job::new(self.publish, self.cancel)
    }
}

type Publish<P> = Box<dyn Fn(&P) + Send + Sync>;
type Work<'a, T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<T>> + Send + 'a>>;

/// What one job differs by besides its contract. Spawning, coalescing,
/// cancellation, terminal classification, event construction and logging are
/// the runner's.
pub(super) struct Spec {
    /// The caller's job id; empty generates one from `prefix`.
    pub id: String,
    pub prefix: &'static str,
    /// What the job holds for as long as it runs. `None` admits any number of
    /// this job at once.
    pub claim: Option<Claim>,
    /// The entry the job acts on; `None` for a global job or one whose entry
    /// does not exist yet.
    pub subject: Option<JobSubject>,
    pub admission: kernel::Admission,
}

impl Spec {
    pub(super) fn subject(kind: EntryKind, id: &str) -> Option<JobSubject> {
        Some(JobSubject {
            kind,
            id: id.to_string(),
        })
    }
}

type Registry = Arc<Mutex<HashMap<String, JobInfo>>>;

/// Every job family, one `start_*` function each (in the family's own file),
/// over the collaborators they share.
pub struct Jobs {
    engine: Arc<engine::Engine>,
    hub: Arc<crate::runtime::EventHub>,
    cancellations: Cancellations,
    running: Registry,
    pub(super) claims: Claims,
    pub(super) processes: Arc<ProcessSupervisor>,
    pub(super) plugins: Arc<kernel::Plugins>,
    /// Session ids reserved between seq allocation and the supervisor accepting
    /// them, so two concurrent launches of one instance can't collide on a seq.
    pub(super) reserved: Arc<Mutex<HashSet<String>>>,
}

/// Every `start_*` takes the admission, so a job cannot be started without
/// counting its owners as running until it settles.
pub struct Admitted<'a> {
    jobs: &'a Jobs,
    pub(super) admission: kernel::Admission,
}

impl std::ops::Deref for Admitted<'_> {
    type Target = Jobs;
    fn deref(&self) -> &Jobs {
        self.jobs
    }
}

impl Jobs {
    pub fn new(
        engine: Arc<engine::Engine>,
        hub: Arc<crate::runtime::EventHub>,
        claims: Claims,
        processes: Arc<ProcessSupervisor>,
        plugins: Arc<kernel::Plugins>,
        cancellations: Cancellations,
    ) -> Self {
        Jobs {
            engine,
            hub,
            cancellations,
            running: Registry::default(),
            claims,
            processes,
            plugins,
            reserved: Arc::default(),
        }
    }

    pub fn admitted(&self, admission: kernel::Admission) -> Admitted<'_> {
        Admitted {
            jobs: self,
            admission,
        }
    }

    /// Every job still running, oldest first.
    pub fn list(&self) -> Vec<JobInfo> {
        let mut jobs: Vec<JobInfo> = self.running.lock().unwrap().values().cloned().collect();
        jobs.sort_by(|a, b| a.started_unix.cmp(&b.started_unix).then(a.id.cmp(&b.id)));
        jobs
    }

    /// Run `work` off-thread, publishing its progress and terminal outcome.
    /// Returns the job id.
    pub(super) fn run<C, W>(&self, spec: Spec, work: W) -> String
    where
        C: Job,
        C::Progress: Coalescible + Send + Sync + 'static,
        C::Done: Send + 'static,
        W: for<'a> FnOnce(&'a engine::Engine, Reporter<'a, C::Progress>) -> Work<'a, C::Done>
            + Send
            + 'static,
    {
        let id = job_id(spec.id, spec.prefix);
        let rewrites = spec.claim.as_ref().is_some_and(Claim::rewrites);
        let claim = spec.claim;
        let admission = spec.admission;
        let plugins = self.plugins.clone();
        let engine = self.engine.clone();
        let hub = self.hub.clone();
        let cancellations = self.cancellations.clone();
        let running = self.running.clone();
        let subject = spec.subject;
        let (job_id, kind) = (id.clone(), spec.prefix);
        tracing::info!(job = %id, kind, "job started");

        running.lock().unwrap().insert(
            id.clone(),
            JobInfo {
                id: id.clone(),
                channel: C::CHANNEL.to_string(),
                subject: subject.clone(),
                started_unix: common::now_unix().max(0) as u64,
                progress: None,
            },
        );

        let (cancel, registered) = cancellations.register(&job_id);
        // A spawned task loses the handler's chain; a provider the job reaches must continue it.
        let chain = kernel::Chain::calling();
        tokio::spawn(chain.scope(async move {
            let _claim = claim;
            let _admission = admission;
            let _registered = registered;

            let publish_hub = hub.clone();
            let publish_id = job_id.clone();
            let publish_subject = subject.clone();
            let publish_running = running.clone();
            let publish: Publish<C::Progress> =
                Box::new(coalesce_progress(move |progress: &C::Progress| {
                    let value = serde_json::to_value(progress).ok();
                    if let Some(info) = publish_running.lock().unwrap().get_mut(&publish_id) {
                        info.progress = value;
                    }
                    publish_hub.publish(&job_event::<C>(
                        &publish_id,
                        &publish_subject,
                        JobState::Progress(progress),
                    ));
                }));

            let outcome = work(
                &engine,
                Reporter {
                    publish: publish.as_ref(),
                    cancel: &cancel,
                },
            )
            .await;

            let event = match outcome {
                Ok(done) => {
                    tracing::info!(job = %job_id, kind, "job done");
                    if let (true, Some(JobSubject { kind, id })) = (rewrites, &subject) {
                        match kind {
                            EntryKind::Instance => plugins.instance_changed(id),
                            EntryKind::Server => plugins.server_changed(id),
                        }
                    }
                    job_event::<C>(&job_id, &subject, JobState::Done(&done))
                }
                Err(e) if engine::is_cancelled(&e) => {
                    tracing::info!(job = %job_id, kind, "job cancelled");
                    job_event::<C>(&job_id, &subject, JobState::Cancelled)
                }
                Err(e) => {
                    tracing::error!(job = %job_id, kind, error = format!("{e:#}"), "job failed");
                    job_event::<C>(
                        &job_id,
                        &subject,
                        JobState::Failed {
                            error: crate::runtime::engine_error(e),
                        },
                    )
                }
            };
            running.lock().unwrap().remove(&job_id);
            hub.publish(&event);
        }));
        id
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// A job invented for the tests: the runner never looks inside a payload,
    /// so one stand-in contract exercises every path.
    mod stand_in {
        use serde::{Deserialize, Serialize};

        #[derive(Serialize, Deserialize, Clone)]
        pub struct Progress {
            pub done: u64,
        }
        impl super::super::Coalescible for Progress {
            type Phase = ();
            fn phase(&self) {}
            fn ratio(&self) -> f64 {
                self.done as f64 / 1000.0
            }
        }

        #[derive(Serialize, Deserialize)]
        pub struct Done {}

        pub struct Test;
        impl proto::Contract for Test {
            const CHANNEL: &'static str = "test.start";
            type Params = proto::Empty;
            type Result = proto::job::JobStarted;
        }
        impl proto::job::Job for Test {
            type Progress = Progress;
            type Done = Done;
        }
    }

    struct Harness {
        jobs: Jobs,
        plugins: Arc<kernel::Plugins>,
        events: tokio::sync::mpsc::UnboundedReceiver<String>,
        _home: tempfile::TempDir,
    }

    fn harness() -> Harness {
        let home = tempfile::tempdir().expect("temp home");
        let engine = Arc::new(engine::Engine::new(Some(home.path())));
        let hub = Arc::new(crate::runtime::EventHub::default());
        let (tx, events) = tokio::sync::mpsc::unbounded_channel();
        hub.subscribe(1, tx, None, false);
        let processes = engine.processes().clone();
        let plugins =
            Arc::new(kernel::Plugins::new(home.path(), Vec::new(), None).expect("registry"));
        Harness {
            plugins: plugins.clone(),
            jobs: Jobs::new(
                engine,
                hub,
                Claims::default(),
                processes,
                plugins,
                Cancellations::default(),
            ),
            events,
            _home: home,
        }
    }

    fn start<W>(harness: &Harness, work: W) -> String
    where
        W: for<'a> FnOnce(
                &'a engine::Engine,
                Reporter<'a, stand_in::Progress>,
            ) -> Work<'a, stand_in::Done>
            + Send
            + 'static,
    {
        let spec = Spec {
            id: String::new(),
            prefix: "test",
            claim: None,
            subject: Spec::subject(EntryKind::Server, "smp"),
            admission: harness.plugins.admit(&[]).unwrap(),
        };
        harness.jobs.run::<stand_in::Test, _>(spec, work)
    }

    #[tokio::test]
    async fn a_job_holds_its_admission_until_it_settles() {
        use crate::runtime::workload::tests::registry;
        use kernel::PluginError;

        let mut harness = harness();
        let plugins = registry(harness._home.path(), &["owner"]);
        let admission = plugins.admit(&["owner"]).unwrap();
        let (reached, reached_rx) = tokio::sync::oneshot::channel::<()>();
        let (release, release_rx) = tokio::sync::oneshot::channel::<()>();
        let spec = Spec {
            id: String::new(),
            prefix: "test",
            claim: None,
            subject: None,
            admission: harness.jobs.admitted(admission).admission,
        };
        harness.jobs.run::<stand_in::Test, _>(spec, move |_, _| {
            Box::pin(async move {
                let _ = reached.send(());
                let _ = release_rx.await;
                Ok(stand_in::Done {})
            })
        });
        reached_rx.await.unwrap();

        assert!(matches!(
            plugins.disable("owner", false).await,
            Err(PluginError::Busy(id)) if id == "owner"
        ));
        release.send(()).unwrap();
        topics(&mut harness.events).await;
        plugins.disable("owner", false).await.unwrap();
    }

    #[tokio::test]
    async fn a_job_continues_the_chain_of_the_call_that_started_it() {
        let mut harness = harness();
        let caller = kernel::Chain::default().enter("acme").unwrap();
        let (seen, seen_rx) = tokio::sync::oneshot::channel();
        caller
            .clone()
            .scope(async {
                start(&harness, move |_, _| {
                    Box::pin(async move {
                        let _ = seen.send(kernel::Chain::calling());
                        Ok(stand_in::Done {})
                    })
                })
            })
            .await;
        assert_eq!(seen_rx.await.unwrap(), caller);
        topics(&mut harness.events).await;
    }

    #[tokio::test]
    async fn a_job_is_listed_with_its_subject_and_progress_until_it_settles() {
        for outcome in ["done", "failed", "cancelled"] {
            let mut harness = harness();
            let (reached, reached_rx) = tokio::sync::oneshot::channel::<()>();
            let (release, release_rx) = tokio::sync::oneshot::channel::<()>();
            let id = start(&harness, move |_, reporter| {
                Box::pin(async move {
                    reporter.checked()(&stand_in::Progress { done: 500 })?;
                    let _ = reached.send(());
                    let _ = release_rx.await;
                    match outcome {
                        "done" => Ok(stand_in::Done {}),
                        "failed" => Err(anyhow::anyhow!("no")),
                        _ => {
                            reporter.cancel().cancel();
                            reporter.cancel().check()?;
                            Ok(stand_in::Done {})
                        }
                    }
                })
            });
            reached_rx.await.unwrap();

            let listed = harness.jobs.list();
            assert_eq!(listed.len(), 1);
            assert_eq!(listed[0].id, id);
            assert_eq!(listed[0].channel, "test.start");
            assert_eq!(listed[0].subject, Spec::subject(EntryKind::Server, "smp"));
            assert_eq!(listed[0].progress, Some(serde_json::json!({ "done": 500 })));

            release.send(()).unwrap();
            let seen = topics(&mut harness.events).await;
            assert_eq!(seen.last().map(String::as_str), Some(outcome));
            assert!(harness.jobs.list().is_empty(), "{outcome} must unlist");
        }
    }

    /// The state of every job event published so far, drained.
    async fn topics(events: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<String> {
        let mut seen = Vec::new();
        while let Ok(Some(frame)) =
            tokio::time::timeout(Duration::from_millis(500), events.recv()).await
        {
            let value: serde_json::Value = serde_json::from_str(&frame).expect("a frame");
            assert_eq!(value["event"], "job");
            assert_eq!(value["payload"]["channel"], "test.start");
            seen.push(
                value["payload"]["state"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
            );
        }
        seen
    }

    #[tokio::test]
    async fn progress_is_coalesced_and_the_job_settles_on_done() {
        let mut harness = harness();
        start(&harness, |_, reporter| {
            Box::pin(async move {
                let report = reporter.checked();
                // A flood of sub-epsilon ticks, as an assets pass emits.
                for done in 0..=1000 {
                    report(&stand_in::Progress { done })?;
                }
                Ok(stand_in::Done {})
            })
        });

        let seen = topics(&mut harness.events).await;
        assert_eq!(seen.last().map(String::as_str), Some("done"));
        let progress = seen.iter().filter(|t| *t == "progress").count();
        assert!(
            (1..=210).contains(&progress),
            "every job is coalesced by the runner, got {progress} of 1001 ticks"
        );
    }
}
