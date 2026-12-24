use api::servers::{LogLevel, LogLine, LogSource};
use clap::builder::styling::{AnsiColor, Style};

const COMMAND: Style = Style::new().bold();
const HESTIA: Style = AnsiColor::Cyan.on_default();
const WARNING: Style = AnsiColor::Yellow.on_default();
const ERROR: Style = AnsiColor::Red.on_default();

pub fn log_line(line: &LogLine) -> String {
    let (style, prefix) = match line.source {
        LogSource::Server => (level(line), ""),
        LogSource::Command => (COMMAND, "> "),
        LogSource::Hestia => (HESTIA, "[hestia] "),
    };
    format!("{style}{prefix}{}{style:#}", line.text)
}

fn level(line: &LogLine) -> Style {
    match line.mark.map(|mark| mark.level) {
        Some(LogLevel::Error) => ERROR,
        Some(LogLevel::Warn) => WARNING,
        Some(LogLevel::Info) | None => Style::new(),
    }
}
