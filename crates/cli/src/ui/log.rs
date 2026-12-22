use api::servers::{LogLine, LogSource};
use clap::builder::styling::{AnsiColor, Style};

const COMMAND: Style = Style::new().bold();
const HESTIA: Style = AnsiColor::Cyan.on_default();
const WARNING: Style = AnsiColor::Yellow.on_default();
const ERROR: Style = AnsiColor::Red.on_default();
const WARNING_TAGS: [&str; 3] = ["/WARN]", "/WARN ", "[WARNING]"];
const ERROR_TAGS: [&str; 5] = ["/ERROR]", "/ERROR ", "/FATAL]", "/FATAL ", "[SEVERE]"];

pub fn log_line(line: &LogLine) -> String {
    let (style, prefix) = match line.source {
        LogSource::Server => (level(&line.text), ""),
        LogSource::Command => (COMMAND, "> "),
        LogSource::Hestia => (HESTIA, "[hestia] "),
    };
    format!("{style}{prefix}{}{style:#}", line.text)
}

fn level(text: &str) -> Style {
    let tagged = |tags: &[&str]| tags.iter().any(|tag| text.contains(tag));
    if tagged(&ERROR_TAGS) {
        ERROR
    } else if tagged(&WARNING_TAGS) {
        WARNING
    } else {
        Style::new()
    }
}
