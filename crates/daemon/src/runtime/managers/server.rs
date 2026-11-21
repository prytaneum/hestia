use engine::{Engine, ServerCreateSpec, ServerRecord, ServerUpdateSpec};
use kernel::Chain;
use proto::error::EntryKind;
use proto::process::ProcessState;
use proto::server::{
    ServerCreate, ServerCreateParams, ServerDone, ServerUpdate, ServerUpdateParams,
    ServerWorldImport, ServerWorldImportParams,
};
use proto::warning::WarningInfo;

use super::gate::Gate;
use super::job::{Admitted, Spec};
use crate::runtime::{
    create_key, jvm_hooked, launch_server, server_info, server_process_id, stop_server, Claim,
    JobKind,
};

/// What both server jobs settle with: the wire's view of the server, plus
/// whatever the provision degraded on. Assembled where the engine is in reach.
fn provisioned(engine: &Engine, outcome: (engine::ServerRecord, Vec<WarningInfo>)) -> ServerDone {
    let (record, warnings) = outcome;
    ServerDone {
        server: server_info(engine, record, None),
        warnings,
        failures: Vec::new(),
    }
}

impl Admitted<'_> {
    /// Start a provisioning job off-thread, one per server name at a time.
    /// Returns the job id, or `None` if that name is already being created.
    pub fn start_server_create(&self, params: ServerCreateParams) -> Option<String> {
        let name = match params.name.trim() {
            "" => format!("{}-{}", params.flavor, params.version),
            name => name.to_string(),
        };
        let claim = self
            .claims
            .claim(create_key(&name), JobKind::Install)
            .ok()?;
        let spec = Spec {
            id: params.id.clone(),
            prefix: "server-create",
            claim: Some(claim),
            subject: None,
            admission: self.admission.clone(),
        };

        Some(self.run::<ServerCreate, _>(spec, move |engine, reporter| {
            Box::pin(async move {
                let create = ServerCreateSpec {
                    name: params.name,
                    edition: params.edition,
                    flavor: params.flavor,
                    version: params.version,
                    loader_version: params.loader_version,
                    port: params.port,
                    config: params.config,
                    eula: params.eula,
                };
                let outcome = engine.provision_server(create, &reporter.job()).await?;
                Ok(provisioned(engine, outcome))
            })
        }))
    }

    /// Start an update job off-thread; `claim` is the server's, taken by the
    /// guard that admitted it. With `restart`, a running server is stopped
    /// first and started again once the update settles, whichever way it
    /// settles. `chain` is the caller's: a person's is empty.
    pub fn start_server_update(
        &self,
        record: ServerRecord,
        params: ServerUpdateParams,
        claim: Claim,
        chain: Chain,
    ) -> String {
        let spec = Spec {
            id: params.id.clone(),
            prefix: "server-update",
            claim: Some(claim),
            subject: Spec::subject(EntryKind::Server, &record.id),
            admission: self.admission.clone(),
        };
        let processes = self.processes.clone();
        let plugins = self.plugins.clone();

        self.run::<ServerUpdate, _>(spec, move |engine, reporter| {
            let gate = Gate::new(plugins.clone(), chain.clone());
            Box::pin(async move {
                let process_id = server_process_id(&record.id);
                let stopped = params.restart
                    && processes
                        .status(&process_id)
                        .is_some_and(|p| p.state == ProcessState::Running);
                let hooked = match stopped {
                    true => {
                        let hooked = jvm_hooked(engine, &plugins, &record.id, &Chain::default()).await?;
                        stop_server(&processes, &record).await?;
                        Some(hooked)
                    }
                    false => None,
                };
                let update = ServerUpdateSpec {
                    server: record.id.clone(),
                    version: params.version,
                    loader_version: params.loader_version,
                    allow_downgrade: params.allow_downgrade,
                };
                let outcome = engine
                    .update_server_with_pack(update, params.pack, &reporter.job().with_gate(&gate))
                    .await;
                let restarted = match &hooked {
                    Some(hooked) => {
                        Some(launch_server(engine, &processes, &record.id, hooked).await)
                    }
                    None => None,
                };
                if let Some(Err(error)) = &restarted {
                    tracing::warn!(server = %record.id, error = %error, "server not restarted after its update");
                }
                let changed = outcome?;
                let mut done = provisioned(engine, (changed.record, changed.warnings));
                done.failures = changed.failures;
                done.server.process = processes.status(&process_id);
                match restarted {
                    Some(Ok(_)) => {}
                    Some(Err(error)) => done.warnings.push(WarningInfo::ServerNotRestarted {
                        server: record.name,
                        detail: error.to_string(),
                    }),
                    None => {}
                }
                Ok(done)
            })
        })
    }
}

impl Admitted<'_> {
    /// Start a `.mcworld` import off-thread; `claim` is the server's.
    pub fn start_world_import(
        &self,
        record: ServerRecord,
        params: ServerWorldImportParams,
        claim: Claim,
    ) -> String {
        let spec = Spec {
            id: params.id.clone(),
            prefix: "server-world-import",
            claim: Some(claim),
            subject: Spec::subject(EntryKind::Server, &record.id),
            admission: self.admission.clone(),
        };

        self.run::<ServerWorldImport, _>(spec, move |engine, reporter| {
            Box::pin(async move {
                let world = engine.import_server_world(
                    &record.id,
                    &params.path,
                    params.activate,
                    &reporter.job(),
                )?;
                Ok(world)
            })
        })
    }
}
