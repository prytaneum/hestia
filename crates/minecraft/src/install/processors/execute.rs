use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use tokio::io::{AsyncRead, AsyncReadExt};

use super::variables::{Value, Variables};
use crate::game::{GameError, GamePaths, Processor, ResolvedVersion, Side};
use crate::install::{InstallProgress, InstallTarget};
use crate::process::{LaunchSpec, Secrets};

const MEMORY_MAX: u32 = 2048;
const OUTPUT_TAIL: usize = 20;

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
    let total = processors.len() as u64;
    on_progress(InstallProgress::Process { done: 0, total });
    for (done, processor) in (1..).zip(processors) {
        execute(paths, processor, &variables, target).await?;
        on_progress(InstallProgress::Process { done, total });
    }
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

#[tracing::instrument(skip_all, fields(jar = %processor.jar))]
async fn execute(
    paths: &GamePaths,
    processor: &Processor,
    variables: &Variables,
    target: &InstallTarget<'_>,
) -> Result<(), GameError> {
    let failed = |detail: String| GameError::Processor {
        jar: processor.jar.clone(),
        detail,
    };
    let jar = variables.library(&processor.jar)?;
    let main_class = main_class(&jar)
        .await?
        .ok_or_else(|| failed("jar declares no main class".to_owned()))?;
    let classpath = processor
        .classpath
        .iter()
        .map(|name| variables.library(name))
        .chain(std::iter::once(Ok(jar)))
        .map(|path| path.map(|path| path.to_string_lossy().into_owned()))
        .collect::<Result<Vec<_>, _>>()?
        .join(target.os.classpath_separator());
    let arguments = processor
        .args
        .iter()
        .map(|argument| variables.render(argument))
        .collect::<Result<Vec<_>, _>>()?;

    let java = &target.runtime.executable;
    let java_home = target.runtime.home();
    let spec = LaunchSpec {
        java: java.clone(),
        java_home: java_home.clone(),
        main_class,
        game_dir: paths.libraries.clone(),
        memory_max: MEMORY_MAX,
        jvm_args: vec![format!("-Xmx{MEMORY_MAX}M"), "-cp".to_owned(), classpath],
        game_args: arguments,
        env: Vec::new(),
        read_only: [paths.versions.clone()]
            .into_iter()
            .chain(java_home)
            .collect(),
        read_write: vec![paths.libraries.clone()],
    };
    tracing::debug!(?spec, "running install processor");

    let mut child = target
        .runner
        .spawn(spec, &Secrets::default())
        .map_err(GameError::io(java))?;
    let (stdout, stderr) = tokio::join!(drain(child.take_stdout()), drain(child.take_stderr()));
    let status = child.wait().await.map_err(GameError::io(java))?;
    if status.success() {
        tracing::debug!(%stdout, "install processor finished");
        return Ok(());
    }
    let output = if stderr.trim().is_empty() {
        stdout
    } else {
        stderr
    };
    Err(failed(tail(&output)))
}

async fn drain(stream: Option<Box<dyn AsyncRead + Send + Unpin>>) -> String {
    let mut bytes = Vec::new();
    if let Some(mut stream) = stream
        && let Err(error) = stream.read_to_end(&mut bytes).await
    {
        tracing::warn!(%error, "failed to read install processor output");
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn tail(output: &str) -> String {
    let lines: Vec<_> = output.lines().collect();
    lines[lines.len().saturating_sub(OUTPUT_TAIL)..].join("\n")
}

const MANIFEST: &str = "META-INF/MANIFEST.MF";
const MAIN_CLASS: &str = "Main-Class:";

async fn main_class(jar: &Path) -> Result<Option<String>, GameError> {
    let path: PathBuf = jar.to_path_buf();
    tokio::task::spawn_blocking(move || read(&path).map_err(GameError::io(&path)))
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
}

fn read(jar: &Path) -> io::Result<Option<String>> {
    let mut archive = zip::ZipArchive::new(BufReader::new(File::open(jar)?))?;
    let mut manifest = String::new();
    archive.by_name(MANIFEST)?.read_to_string(&mut manifest)?;
    Ok(manifest
        .lines()
        .find_map(|line| line.strip_prefix(MAIN_CLASS))
        .map(|class| class.trim().to_owned()))
}
