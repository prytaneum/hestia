//! The `server.properties` schema of a server's own version, which
//! `config set` validates keys against.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use minecraft::data::properties;
use minecraft::launch;
use proto::minecraft::{ProvisionPhase, ProvisionProgress};
use proto::profile::ServerRuntime;

use super::{ServerRecord, Servers};
use crate::game::materialize::OnProgress;
use crate::process::{ProcessSupervisor, Task};

const SCHEMA: &str = "schema.properties";
const SCHEMA_RUN: &str = ".schema";
const GENERATE_TIMEOUT: Duration = Duration::from_secs(60);

impl Servers {
    /// Absent when the generation run could not produce one.
    pub fn schema_path(&self, record: &ServerRecord) -> PathBuf {
        self.server_dir(record).join(SCHEMA)
    }

    pub fn has_schema(&self, record: &ServerRecord) -> bool {
        self.schema_path(record).is_file()
    }

    /// Seed the live file with the keys the shipped schema has and it lacks.
    pub(crate) fn seed_from_schema(&self, record: &ServerRecord) {
        let schema = properties::read_properties(&self.schema_path(record));
        self.seed_live(record, &schema);
    }

    fn seed_live(&self, record: &ServerRecord, schema: &[(String, String)]) {
        let live = self.data_dir(record).join(properties::PROPERTIES);
        if let Err(e) = properties::seed_properties(&live, schema) {
            tracing::warn!(id = %record.id, error = format!("{e:#}"), "cannot seed server.properties");
        }
    }

    /// Run the server once to derive the schema and seed the live file with any
    /// key it is missing. Best-effort: a failure degrades validation (see
    /// [`Servers::has_schema`]) instead of failing the operation.
    pub(crate) async fn derive_properties_schema(
        &self,
        record: &ServerRecord,
        java: &Path,
        processes: &ProcessSupervisor,
        on_progress: OnProgress<'_>,
    ) {
        on_progress.report(&ProvisionProgress {
            phase: ProvisionPhase::Server,
            detail: "generating server.properties".into(),
            ..ProvisionProgress::default()
        });
        match self
            .generate_schema(record, java, processes, on_progress)
            .await
        {
            Ok(schema) if schema.is_empty() => {
                tracing::warn!(id = %record.id, "the schema run wrote no server.properties");
            }
            Ok(schema) => {
                self.seed_live(record, &schema);
                tracing::info!(id = %record.id, keys = schema.len(), "server.properties schema derived");
            }
            Err(e) => {
                tracing::warn!(id = %record.id, error = format!("{e:#}"), "server.properties schema generation failed");
            }
        }
    }

    /// Run the server once in a throwaway directory so it writes the complete
    /// `server.properties` for exactly its version. The run has no `eula.txt`,
    /// so the gate stops it right after the write, before it binds ports or
    /// generates a world.
    async fn generate_schema(
        &self,
        record: &ServerRecord,
        java: &Path,
        processes: &ProcessSupervisor,
        job: OnProgress<'_>,
    ) -> Result<Vec<(String, String)>> {
        let ServerRuntime::Java { jar, .. } = &record.profile.runtime else {
            bail!("only a Java server has a properties schema to derive");
        };
        let scratch = self.server_dir(record).join(SCHEMA_RUN);
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch)
            .with_context(|| format!("cannot create {}", scratch.display()))?;
        let plan = launch::server_schema_plan(
            jar,
            java,
            &self.data_dir(record),
            &scratch,
            record.jvm.flags(),
        );
        let ran = processes
            .run(
                Task {
                    id: format!("schema-{}", record.id),
                    program: &plan.program,
                    args: plan.args.clone(),
                    cwd: plan.cwd.clone(),
                    deadline: GENERATE_TIMEOUT,
                },
                job,
            )
            .await;
        let pristine = scratch.join(properties::PROPERTIES);
        let schema = properties::read_properties(&pristine);
        if !schema.is_empty() {
            std::fs::copy(&pristine, self.schema_path(record))
                .context("cannot store the properties schema")?;
        }
        let _ = std::fs::remove_dir_all(&scratch);
        ran?;
        Ok(schema)
    }
}
