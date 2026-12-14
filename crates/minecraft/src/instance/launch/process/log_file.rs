use std::path::Path;

use chrono::{DateTime, Local};
use tokio::fs::File;
use tokio::io::{AsyncWriteExt, BufWriter};

use crate::instance::LogLine;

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
