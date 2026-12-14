use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::mpsc::UnboundedSender;

use crate::instance::LogStream;
use crate::instance::launch::Redactor;

pub(super) async fn read_lines(
    reader: Box<dyn AsyncRead + Send + Unpin>,
    stream: LogStream,
    redactor: Arc<Redactor>,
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
                let line = redactor.redact(&line).into_owned();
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
