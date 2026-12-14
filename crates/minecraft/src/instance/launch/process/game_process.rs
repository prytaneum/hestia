use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;

use super::log_file::LogFile;
use super::log4j::Log4jParser;
use super::output::read_lines;
use crate::instance::launch::{GameChild, Redactor};
use crate::instance::running::RunningMarker;
use crate::instance::{InstanceError, LaunchWarning, LogLine, LogStream};

const DRAIN_TIMEOUT: Duration = Duration::from_secs(2);

pub struct GameProcess {
    child: Box<dyn GameChild>,
    redactor: Arc<Redactor>,
    game_dir: PathBuf,
    offline: bool,
    memory_max: u32,
    warnings: Vec<LaunchWarning>,
}

impl GameProcess {
    pub(crate) fn new(
        child: Box<dyn GameChild>,
        redactor: Redactor,
        game_dir: PathBuf,
        offline: bool,
        memory_max: u32,
        warnings: Vec<LaunchWarning>,
    ) -> Self {
        Self {
            child,
            redactor: Arc::new(redactor),
            game_dir,
            offline,
            memory_max,
            warnings,
        }
    }

    pub fn pid(&self) -> Option<u32> {
        self.child.pid()
    }

    pub fn offline(&self) -> bool {
        self.offline
    }

    pub fn memory_max(&self) -> u32 {
        self.memory_max
    }

    pub fn warnings(&self) -> &[LaunchWarning] {
        &self.warnings
    }

    #[tracing::instrument(skip_all, fields(pid = ?self.child.pid()))]
    pub async fn wait(
        mut self,
        stop: impl Future<Output = ()>,
        mut on_line: impl FnMut(LogLine),
    ) -> Result<Option<i32>, InstanceError> {
        let (sender, mut lines) = mpsc::unbounded_channel();
        for (stream, reader) in [
            (LogStream::Stdout, self.child.take_stdout()),
            (LogStream::Stderr, self.child.take_stderr()),
        ] {
            if let Some(reader) = reader {
                tokio::spawn(read_lines(
                    reader,
                    stream,
                    self.redactor.clone(),
                    sender.clone(),
                ));
            }
        }
        drop(sender);

        let mut log = LogFile::create(&self.game_dir).await;
        let mut stdout = Log4jParser::new(LogStream::Stdout);
        let mut stderr = Log4jParser::new(LogStream::Stderr);
        let mut emit = async |stream: LogStream, raw: String, log: &mut LogFile| {
            let parser = match stream {
                LogStream::Stdout => &mut stdout,
                LogStream::Stderr => &mut stderr,
            };
            for line in parser.push(raw) {
                log.write(&line).await;
                on_line(line);
            }
        };

        tokio::pin!(stop);
        let mut stopping = false;
        let status = loop {
            tokio::select! {
                Some((stream, raw)) = lines.recv() => emit(stream, raw, &mut log).await,
                status = self.child.wait() => break status,
                () = &mut stop, if !stopping => {
                    stopping = true;
                    tracing::info!("stopping game process");
                    if let Err(error) = self.child.kill().await {
                        tracing::warn!(%error, "failed to kill game process");
                    }
                }
            }
        };

        let _ = tokio::time::timeout(DRAIN_TIMEOUT, async {
            while let Some((stream, raw)) = lines.recv().await {
                emit(stream, raw, &mut log).await;
            }
        })
        .await;
        drop(emit);
        for line in stdout.finish().into_iter().chain(stderr.finish()) {
            log.write(&line).await;
            on_line(line);
        }
        log.flush().await;
        RunningMarker::remove(&self.game_dir).await;

        let status = status.map_err(|error| InstanceError::Internal(error.to_string()))?;
        tracing::info!(code = ?status.code(), "game process exited");
        Ok(status.code())
    }
}
