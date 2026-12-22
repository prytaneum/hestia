use std::path::Path;
use std::sync::Arc;
use ts_rs::TS;

use chrono::{DateTime, Local};
use serde::Serialize;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader, BufWriter};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::{GameChild, Secrets};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LogStream {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, strum::Display, strum::EnumString, TS)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "UPPERCASE", ascii_case_insensitive)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct LogLine {
    pub stream: LogStream,
    pub level: Option<LogLevel>,
    pub time: Option<i64>,
    pub thread: Option<String>,
    pub message: String,
}

pub(crate) fn capture(
    child: &mut dyn GameChild,
    secrets: &Arc<Secrets>,
) -> UnboundedReceiver<(LogStream, String)> {
    let (sender, lines) = unbounded_channel();
    for (stream, reader) in [
        (LogStream::Stdout, child.take_stdout()),
        (LogStream::Stderr, child.take_stderr()),
    ] {
        if let Some(reader) = reader {
            tokio::spawn(read_lines(reader, stream, secrets.clone(), sender.clone()));
        }
    }
    lines
}

async fn read_lines(
    reader: Box<dyn AsyncRead + Send + Unpin>,
    stream: LogStream,
    secrets: Arc<Secrets>,
    lines: UnboundedSender<(LogStream, String)>,
) {
    let mut reader = BufReader::new(reader);
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer).await {
            Ok(0) => break,
            Ok(_) => {
                while matches!(buffer.last(), Some(b'\n' | b'\r')) {
                    buffer.pop();
                }
                let line = String::from_utf8_lossy(&buffer);
                let line = secrets.redact(&line).into_owned();
                if lines.send((stream, line)).is_err() {
                    break;
                }
            }
            Err(error) => {
                tracing::warn!(?stream, %error, "failed to read game output");
                break;
            }
        }
    }
}

const DIR: &str = "logs";
const FILE: &str = "launcher.log";

pub(super) struct LogFile {
    writer: Option<BufWriter<File>>,
}

impl LogFile {
    pub(super) async fn create(game_dir: &Path) -> Self {
        let dir = game_dir.join(DIR);
        let path = dir.join(FILE);
        let file = match tokio::fs::create_dir_all(&dir).await {
            Ok(()) => File::create(&path).await,
            Err(error) => Err(error),
        };
        let writer = file
            .inspect_err(|error| tracing::warn!(path = %path.display(), %error, "failed to open launcher log"))
            .ok()
            .map(BufWriter::new);
        Self { writer }
    }

    pub(super) async fn write(&mut self, line: &LogLine) {
        let Some(writer) = &mut self.writer else {
            return;
        };
        let mut text = String::new();
        if let Some(time) = line.time.and_then(DateTime::from_timestamp_millis) {
            text.push_str(&time.with_timezone(&Local).format("[%H:%M:%S] ").to_string());
        }
        match (&line.thread, line.level) {
            (Some(thread), Some(level)) => text.push_str(&format!("[{thread}/{level}] ")),
            (None, Some(level)) => text.push_str(&format!("[{level}] ")),
            _ => {}
        }
        text.push_str(&line.message);
        text.push('\n');
        if let Err(error) = writer.write_all(text.as_bytes()).await {
            tracing::warn!(%error, "failed to write launcher log");
            self.writer = None;
        }
    }

    pub(super) async fn flush(&mut self) {
        if let Some(writer) = &mut self.writer
            && let Err(error) = writer.flush().await
        {
            tracing::warn!(%error, "failed to flush launcher log");
        }
    }
}
