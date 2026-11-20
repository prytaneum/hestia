use std::path::PathBuf;
use std::sync::Arc;

use engine::{Engine, InstanceUpdateSpec, LaunchRequest, Wrapper};
use kernel::instances::{Hooked, Vetoed};
use kernel::Plugins;
use proto::error::{EntryKind, ErrorInfo};
use proto::instance::{
    InstanceLaunch, InstanceLaunchDone, InstanceUpdate, InstanceUpdateDone, InstanceUpdateParams,
    QuickPlay,
};
use proto::process::{LogSource, ProcessSpec};

use super::job::{Admitted, Spec};
use crate::runtime::{
    instance_info, instance_session_id, instance_session_prefix, start_error, Claim,
    ProcessSupervisor,
};

impl Admitted<'_> {
    /// Start a version change off-thread; `claim` is the instance's, taken by
    /// the guard that admitted it.
    pub fn start_instance_update(
        &self,
        instance_id: String,
        params: InstanceUpdateParams,
        claim: Claim,
    ) -> String {
        let spec = Spec {
            id: params.id.clone(),
            prefix: "instance-update",
            claim: Some(claim),
            subject: Spec::subject(EntryKind::Instance, &instance_id),
            admission: self.admission.clone(),
        };

        self.run::<InstanceUpdate, _>(spec, move |engine, reporter| {
            Box::pin(async move {
                let changed = engine
                    .update_instance_with_pack(
                        InstanceUpdateSpec {
                            instance: instance_id,
                            version: params.version,
                            loader_version: params.loader_version,
                            allow_downgrade: params.allow_downgrade,
                        },
                        params.pack,
                        &reporter.job(),
                    )
                    .await?;
                Ok(InstanceUpdateDone {
                    instance: instance_info(engine, changed.record, Vec::new()),
                    warnings: changed.warnings,
                    failures: changed.failures,
                })
            })
        })
    }

    /// Prepare and spawn a fresh session of an instance off-thread. Instances may
    /// run several sessions at once, so this takes no claim — it does not
    /// refuse a running instance. Returns the launch job id.
    pub fn start_instance_launch(&self, order: LaunchOrder) -> String {
        let LaunchOrder {
            instance_id,
            instance_name,
            account,
            reconcile,
            auto_update,
            quick_play,
            offline,
            replace,
            id,
            chain,
        } = order;
        let (session_id, seq) = self.reserve_session(&instance_id);

        let spec = Spec {
            id,
            prefix: "instance-launch",
            claim: None,
            subject: Spec::subject(EntryKind::Instance, &instance_id),
            admission: self.admission.clone(),
        };

        let processes = self.processes.clone();
        let reserved = self.reserved.clone();
        let plugins = self.plugins.clone();
        self.run::<InstanceLaunch, _>(spec, move |engine, reporter| {
            Box::pin(async move {
                let _content = &auto_update;
                let outcome: anyhow::Result<InstanceLaunchDone> = async {
                    let hooked = before_launch(&plugins, &instance_id, &chain).await?;
                    if !replace.is_empty() && !processes.stop_and_wait(&replace).await {
                        return Err(ErrorInfo::StopTimedOut {
                            name: instance_name,
                        }
                        .into());
                    }
                    launch(
                        engine,
                        &processes,
                        &plugins,
                        hooked,
                        &session_id,
                        LaunchRequest {
                            instance: &instance_id,
                            account: &account,
                            session_seq: seq,
                            reconcile,
                            auto_update: auto_update.is_some(),
                            quick_play,
                            offline,
                        },
                        &reporter.job(),
                    )
                    .await
                }
                .await;
                // The supervisor now owns the id (or the launch failed) — release it.
                reserved.lock().unwrap().remove(&session_id);
                outcome
            })
        })
    }

    /// Claim the next free session id for an instance under the reservation lock,
    /// counting both live sessions and ids already reserved but not yet spawned.
    fn reserve_session(&self, instance_id: &str) -> (String, u32) {
        let prefix = instance_session_prefix(instance_id);
        let mut reserved = self.reserved.lock().unwrap();
        let live_max = self
            .processes
            .list()
            .into_iter()
            .filter_map(|p| {
                p.id.strip_prefix(&prefix)
                    .and_then(|s| s.parse::<u32>().ok())
            })
            .max();
        let mut seq = live_max.map_or(1, |n| n + 1);
        while reserved.contains(&instance_session_id(instance_id, seq)) {
            seq += 1;
        }
        let session_id = instance_session_id(instance_id, seq);
        reserved.insert(session_id.clone());
        (session_id, seq)
    }
}

/// Runs `before-launch` ahead of anything the launch would download or write,
/// so a veto leaves nothing behind. `chain` is the plugins that asked for the
/// launch.
async fn before_launch(
    plugins: &Plugins,
    instance_id: &str,
    chain: &kernel::Chain,
) -> Result<Hooked, ErrorInfo> {
    vetoed(instance_id, plugins.before_launch(instance_id, chain).await)
}

fn vetoed(instance_id: &str, hooked: Hooked) -> Result<Hooked, ErrorInfo> {
    match hooked.vetoed {
        None => Ok(hooked),
        Some(Vetoed { plugin, reason }) => {
            tracing::info!(instance = %instance_id, %plugin, "launch vetoed by a plugin");
            Err(ErrorInfo::HookVetoed {
                plugin,
                hook: "before-launch".into(),
                reason,
            })
        }
    }
}

/// Materialise the instance, then hand the plan to the supervisor under the
/// session's own id and per-session log file, through the wrapper the hooks
/// chose, if any.
async fn launch(
    engine: &Engine,
    processes: &ProcessSupervisor,
    plugins: &Arc<Plugins>,
    hooked: Hooked,
    session_id: &str,
    request: LaunchRequest<'_>,
    on_progress: &engine::Job<'_>,
) -> anyhow::Result<InstanceLaunchDone> {
    let instance_id = request.instance.to_string();
    let auto_updated = request.reconcile && request.auto_update;
    let mut prepared = engine.prepare_instance(request, on_progress).await?;
    if auto_updated {
        plugins.instance_changed(&prepared.record.id);
    }

    let wrapped = hooked.wrapper.map(|wrapper| {
        (
            Wrapper {
                program: PathBuf::from(wrapper.path),
                args: wrapper.args,
            },
            wrapper.program,
        )
    });
    let (wrapper, held) = match wrapped {
        Some((wrapper, held)) => (Some(wrapper), Some(held)),
        None => (None, None),
    };
    prepared
        .plan
        .adjust(&prepared.record.profile.main_class, hooked.jvm, wrapper);

    let spec = ProcessSpec {
        id: session_id.to_string(),
        program: prepared.plan.program.to_string_lossy().into_owned(),
        args: prepared.plan.args,
        log: LogSource::File(prepared.log_file),
        cwd: Some(prepared.plan.cwd),
        env: prepared.plan.env.into_iter().collect(),
        ..ProcessSpec::default()
    };
    let started = match &held {
        Some(program) => {
            processes
                .start_entry_held(EntryKind::Instance, spec, program)
                .await
        }
        None => processes.start_entry(EntryKind::Instance, spec).await,
    };
    match started {
        Ok(info) => {
            plugins.instance_launched(&prepared.record.id, &info.id);
            if let Err(e) = engine.instances().mark_launched(&instance_id) {
                tracing::warn!(instance = %instance_id, error = %e, "failed to stamp last-played");
            }
            Ok(InstanceLaunchDone {
                process_id: info.id,
                pid: info.pid,
                warnings: prepared.warnings,
            })
        }
        Err(e) => Err(start_error("game", e).into()),
    }
}

/// What a caller is asking the manager to launch. The daemon's own order,
/// distinct from the engine's [`LaunchRequest`]: it carries the job id and owns
/// its strings, since the launch outlives the request that asked for it.
pub struct LaunchOrder {
    pub instance_id: String,
    pub instance_name: String,
    /// Account name or uuid; empty picks the sole signed-in one.
    pub account: String,
    /// Off skips the sync/mirror pass — other sessions have the mirror in use.
    pub reconcile: bool,
    /// Set when the setting is on and the content plugin is enabled; the launch
    /// holds it, so content cannot be turned off while the update runs.
    pub auto_update: Option<kernel::Admission>,
    /// Join a world or server on start instead of the title screen.
    pub quick_play: Option<QuickPlay>,
    /// Run unauthenticated instead of contacting Microsoft.
    pub offline: bool,
    /// Session process ids to stop, and wait out, before the launch proceeds.
    pub replace: Vec<String>,
    /// Client-supplied job id; empty asks for an allocated one.
    pub id: String,
    /// The plugins that led to the launch, empty for a person's: a plugin whose
    /// hook is among them is not asked again.
    pub chain: kernel::Chain,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_veto_ends_the_launch_with_its_own_kind_not_an_internal_failure() {
        let hooked = Hooked {
            vetoed: Some(Vetoed {
                plugin: "ann".into(),
                reason: "not tonight".into(),
            }),
            ..Hooked::default()
        };
        let info = engine::error_info(vetoed("x", hooked).unwrap_err().into());
        assert_eq!(
            info,
            ErrorInfo::HookVetoed {
                plugin: "ann".into(),
                hook: "before-launch".into(),
                reason: "not tonight".into()
            }
        );
        assert!(vetoed("x", Hooked::default()).is_ok());
    }
}
