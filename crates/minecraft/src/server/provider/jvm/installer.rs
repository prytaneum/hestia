use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::JvmHost;
use super::host::text;
use crate::java::Runtime;
use crate::process::{GameChild, LaunchSpec, Secrets, capture, kill_tree};
use crate::server::ServerError;
use crate::server::provider::Setup;

const MEMORY_MAX: u32 = 2048;
const HEADLESS: &str = "-Djava.awt.headless=true";
const OUTPUT_TAIL: usize = 20;

struct Installing(Box<dyn GameChild>);

impl Drop for Installing {
    fn drop(&mut self) {
        if let Some(pid) = self.0.pid() {
            kill_tree(pid);
        }
        let _ = self.0.start_kill();
    }
}

pub(super) struct Installer {
    pub jar: PathBuf,
    pub args: Vec<String>,
    pub dir: PathBuf,
    pub env: Vec<(String, String)>,
}

impl JvmHost {
    pub(super) async fn run_installer(
        &self,
        runtime: &Runtime,
        installer: Installer,
        setup: &Setup<'_>,
    ) -> Result<(), ServerError> {
        let spec = LaunchSpec {
            program: runtime.executable.clone(),
            args: vec![
                format!("-Xmx{MEMORY_MAX}M"),
                HEADLESS.to_owned(),
                "-jar".to_owned(),
                text(&installer.jar),
            ]
            .into_iter()
            .chain(installer.args)
            .collect(),
            dir: installer.dir.clone(),
            memory_max: MEMORY_MAX,
            env: installer.env,
            read_only: installer
                .jar
                .parent()
                .map(Path::to_path_buf)
                .into_iter()
                .chain(runtime.home())
                .collect(),
            read_write: vec![installer.dir],
            console: false,
        };
        let child = self
            .toolkit
            .runner
            .spawn(spec, &Secrets::default())
            .map_err(ServerError::io(&runtime.executable))?;
        let mut child = Installing(child);
        let mut lines = capture(child.0.as_mut(), &Arc::new(Secrets::default()));

        let mut tail = VecDeque::with_capacity(OUTPUT_TAIL);
        while let Some((_, line)) = lines.recv().await {
            tracing::debug!(%line, "installer output");
            if tail.len() == OUTPUT_TAIL {
                tail.pop_front();
            }
            tail.push_back(line);
        }
        let status = child
            .0
            .wait()
            .await
            .map_err(ServerError::io(&runtime.executable))?;
        if status.success() {
            return Ok(());
        }
        tail.into_iter().for_each(setup.note);
        Err(ServerError::InstallFailed)
    }
}
