use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::mpsc;

use super::plan::{self, Step};
use super::variables::{Value, Variables};
use crate::core::fs;
use crate::game::{GameError, GamePaths, Processor, ResolvedVersion, Side};
use crate::install::{InstallProgress, InstallTarget};
use crate::java::bundle;
use crate::process::{Entry, LaunchSpec, LogStream, Secrets, read_lines};

const MEMORY_MAX: u32 = 2048;
const OUTPUT_TAIL: usize = 20;
const MAIN_CLASS: &str = "hestia.install.ProcessorRunner";
const DONE: &str = "@hestia/processor-done";
const PLAN: &str = "plan";

pub(in crate::install) fn artifacts(
    paths: &GamePaths,
    resolved: &ResolvedVersion,
    side: Side,
) -> Result<Vec<PathBuf>, GameError> {
    let mut processors = sided(resolved, side).peekable();
    if processors.peek().is_none() {
        return Ok(Vec::new());
    }
    let variables = variables(paths, resolved, side)?;
    let mut artifacts = Vec::new();
    for processor in processors {
        for argument in &processor.args {
            artifacts.extend(variables.paths(argument)?);
        }
    }
    Ok(artifacts)
}

pub(in crate::install) async fn run(
    paths: &GamePaths,
    resolved: &ResolvedVersion,
    target: &InstallTarget<'_>,
    on_progress: &mut impl FnMut(InstallProgress),
) -> Result<(), GameError> {
    let processors: Vec<_> = sided(resolved, target.side).collect();
    if processors.is_empty() {
        return Ok(());
    }
    let variables = variables(paths, resolved, target.side)?;
    let steps = processors
        .iter()
        .map(|processor| Step::new(processor, &variables))
        .collect::<Result<Vec<_>, _>>()?;
    let total = processors.len() as u64;
    on_progress(InstallProgress::Process { done: 0, total });

    let dir = paths.staging_dir("processors", &resolved.id);
    let result = execute(paths, &dir, &processors, &steps, target, &mut |done| {
        on_progress(InstallProgress::Process { done, total });
    })
    .await;
    fs::discard(&dir).await;
    result?;
    tracing::info!(total, "install processors finished");
    Ok(())
}

fn sided(resolved: &ResolvedVersion, side: Side) -> impl Iterator<Item = &Processor> {
    resolved
        .info
        .processors
        .iter()
        .filter(move |processor| processor.runs_on(side))
}

fn variables(
    paths: &GamePaths,
    resolved: &ResolvedVersion,
    side: Side,
) -> Result<Variables, GameError> {
    let root = paths.libraries.parent().ok_or_else(|| {
        GameError::Internal(format!("{} has no parent", paths.libraries.display()))
    })?;
    Variables::new(
        &paths.libraries,
        &resolved.info.data,
        side,
        [
            ("SIDE", Value::Text(side.to_string())),
            (
                "MINECRAFT_JAR",
                Value::Path(paths.game_jar(&resolved.game, side)),
            ),
            ("MINECRAFT_VERSION", Value::Text(resolved.game.clone())),
            ("LIBRARY_DIR", Value::Path(paths.libraries.clone())),
            ("ROOT", Value::Path(root.to_path_buf())),
        ],
    )
}

#[tracing::instrument(skip_all, fields(processors = processors.len()))]
async fn execute(
    paths: &GamePaths,
    dir: &Path,
    processors: &[&Processor],
    steps: &[Step],
    target: &InstallTarget<'_>,
    on_done: &mut impl FnMut(u64),
) -> Result<(), GameError> {
    let plan = dir.join(PLAN);
    fs::write_atomic(&plan, &plan::encode(steps)?)
        .await
        .map_err(GameError::io(&plan))?;
    let bundle_dir = paths.bundle_dir();
    let jar = bundle::install(&bundle_dir)
        .await
        .map_err(GameError::io(&bundle_dir))?;

    let java = &target.runtime.executable;
    let java_home = target.runtime.home();
    let spec = LaunchSpec {
        java: java.clone(),
        java_home: java_home.clone(),
        entry: Entry::Class(MAIN_CLASS.to_owned()),
        game_dir: dir.to_path_buf(),
        memory_max: MEMORY_MAX,
        jvm_args: vec![
            format!("-Xmx{MEMORY_MAX}M"),
            "-Dstdout.encoding=UTF-8".to_owned(),
            "-Dstderr.encoding=UTF-8".to_owned(),
            "-cp".to_owned(),
            jar.to_string_lossy().into_owned(),
        ],
        game_args: vec![PLAN.to_owned()],
        env: Vec::new(),
        read_only: [paths.versions.clone(), bundle_dir]
            .into_iter()
            .chain(java_home)
            .collect(),
        read_write: vec![paths.libraries.clone(), dir.to_path_buf()],
        console: false,
    };
    tracing::debug!(?spec, "running install processors");

    let mut child = target
        .runner
        .spawn(spec, &Secrets::default())
        .map_err(GameError::io(java))?;
    let (sender, mut lines) = mpsc::unbounded_channel();
    let secrets = Arc::new(Secrets::default());
    for (stream, reader) in [
        (LogStream::Stdout, child.take_stdout()),
        (LogStream::Stderr, child.take_stderr()),
    ] {
        if let Some(reader) = reader {
            tokio::spawn(read_lines(reader, stream, secrets.clone(), sender.clone()));
        }
    }
    drop(sender);

    let mut done = 0;
    let mut tail = VecDeque::with_capacity(OUTPUT_TAIL);
    while let Some((stream, line)) = lines.recv().await {
        if stream == LogStream::Stdout && line == DONE {
            done += 1;
            tail.clear();
            on_done(done as u64);
            continue;
        }
        tracing::debug!(?stream, %line, "install processor output");
        if tail.len() == OUTPUT_TAIL {
            tail.pop_front();
        }
        tail.push_back(line);
    }
    let status = child.wait().await.map_err(GameError::io(java))?;
    if status.success() && done == processors.len() {
        return Ok(());
    }

    let failed = processors
        .get(done)
        .or(processors.last())
        .map_or_else(String::new, |processor| processor.jar.clone());
    let detail = if tail.is_empty() {
        format!("processor runner exited with {status}")
    } else {
        Vec::from(tail).join("\n")
    };
    Err(GameError::Processor {
        jar: failed,
        detail,
    })
}
