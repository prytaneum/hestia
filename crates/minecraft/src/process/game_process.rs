use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;

use super::{GameChild, RunningMarker, Secrets};
use super::{Log4jParser, LogFile, LogLine, LogStream, read_lines};

const DRAIN_TIMEOUT: Duration = Duration::from_secs(2);

pub struct GameProcess {
    child: Box<dyn GameChild>,
    secrets: Arc<Secrets>,
    game_dir: PathBuf,
    memory_max: u32,
}

impl GameProcess {
    pub(crate) fn new(
        child: Box<dyn GameChild>,
        secrets: Secrets,
        game_dir: PathBuf,
        memory_max: u32,
    ) -> Self {
        Self {
            child,
            secrets: Arc::new(secrets),
            game_dir,
            memory_max,
        }
    }

    pub fn pid(&self) -> Option<u32> {
        self.child.pid()
    }

    pub fn memory_max(&self) -> u32 {
        self.memory_max
    }

    #[tracing::instrument(skip_all, fields(pid = ?self.child.pid()))]
    pub async fn wait(
        mut self,
        stop: impl Future<Output = ()>,
        mut on_line: impl FnMut(LogLine),
    ) -> std::io::Result<Option<i32>> {
        let (sender, mut lines) = mpsc::unbounded_channel();
        for (stream, reader) in [
            (LogStream::Stdout, self.child.take_stdout()),
            (LogStream::Stderr, self.child.take_stderr()),
        ] {
            if let Some(reader) = reader {
                tokio::spawn(read_lines(
                    reader,
                    stream,
                    self.secrets.clone(),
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

        let status = status?;
        tracing::info!(code = ?status.code(), stopping, "game process exited");
        Ok(status.code().filter(|_| !stopping))
    }
}
