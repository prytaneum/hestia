use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use chrono::{DateTime, Days, Local, NaiveDate, NaiveTime, Utc};
use flate2::read::MultiGzDecoder;
use regex::Regex;
use uuid::Uuid;

use super::files::ensure_inside;
use super::provider::LogLayout;
use super::{LogLevel, LogMark, ServerError, ServerManager, ServerStatus};
use crate::core::fs;

const COMPRESSED: &str = "gz";
const HEAD: u64 = 8 * 1024;
const MAX_TEXT: usize = 8 * 1024 * 1024;
const CHUNK: usize = 64 * 1024;
const DATE: &str = "%Y-%m-%d";
const LOG_TIME: &str = "%H:%M:%S";
const REPORT_TIME: &str = "%H.%M.%S";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogKind {
    Log,
    Crash,
}

#[derive(Debug, Clone)]
pub struct LogFile {
    pub path: String,
    pub kind: LogKind,
    pub at: DateTime<Utc>,
    pub size: u64,
    pub cause: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LogText {
    pub lines: Vec<MarkedLine>,
    pub truncated: bool,
}

#[derive(Debug, Clone)]
pub struct MarkedLine {
    pub text: String,
    pub mark: Option<LogMark>,
}

pub(super) struct LogReader {
    entry: Regex,
    level: Regex,
    trace: Regex,
}

impl LogReader {
    pub(super) fn new(layout: &LogLayout) -> Self {
        Self {
            entry: regex(layout.entry),
            level: regex(layout.level),
            trace: regex(layout.trace),
        }
    }

    pub(super) fn mark(&self, line: &str) -> Option<LogMark> {
        let lead = self.entry.find(line)?.as_str();
        let level = match self.level.captures(lead) {
            Some(found) if found.name("warn").is_some() => LogLevel::Warn,
            Some(_) => LogLevel::Error,
            None => LogLevel::Info,
        };
        Some(LogMark {
            level,
            lead: u32::try_from(lead.encode_utf16().count()).unwrap_or(0),
        })
    }

    fn mark_report(&self, line: &str) -> LogMark {
        let level = if self.trace.is_match(line) {
            LogLevel::Error
        } else {
            LogLevel::Info
        };
        LogMark { level, lead: 0 }
    }
}

struct Patterns {
    log_name: Regex,
    time: Regex,
    report_name: Regex,
    cause: Regex,
}

impl Patterns {
    fn new(layout: &LogLayout) -> Self {
        Self {
            log_name: regex(layout.log_name),
            time: regex(layout.time),
            report_name: regex(layout.report_name),
            cause: regex(layout.cause),
        }
    }
}

impl ServerManager {
    pub async fn log_files(&self, server: &str) -> Result<Vec<LogFile>, ServerError> {
        let record = self.find(server).await?;
        let layout = self.providers.get(&record.software)?.profile().logs;
        let status = self.session(record.id).status();
        let writing = matches!(
            status,
            ServerStatus::Starting | ServerStatus::Running | ServerStatus::Stopping
        );
        let root = self.dir(record.id);
        for folder in [layout.logs, layout.reports] {
            ensure_inside(&root, &root.join(folder)).await?;
        }
        Ok(fs::blocking(move || list(&root, &layout, writing)).await)
    }

    pub async fn log_text(&self, server: &str, path: &str) -> Result<LogText, ServerError> {
        let record = self.find(server).await?;
        let layout = self.providers.get(&record.software)?.profile().logs;
        let name = [layout.logs, layout.reports]
            .into_iter()
            .find_map(|folder| {
                let name = path.strip_prefix(folder)?.strip_prefix('/')?;
                fs::is_single(name).then_some((folder, name))
            });
        let Some((folder, name)) = name else {
            return Err(ServerError::FileNotFound(path.to_owned()));
        };
        let root = self.dir(record.id);
        let file = root.join(folder).join(name);
        if !file.is_file() {
            return Err(ServerError::FileNotFound(path.to_owned()));
        }
        ensure_inside(&root, &file).await?;
        let source = file.clone();
        let is_report = folder == layout.reports;
        fs::blocking(move || {
            let reader = LogReader::new(&layout);
            let (text, truncated) = tail(&source)?;
            let lines = text
                .lines()
                .map(|line| MarkedLine {
                    text: line.to_owned(),
                    mark: if is_report {
                        Some(reader.mark_report(line))
                    } else {
                        reader.mark(line)
                    },
                })
                .collect();
            Ok(LogText { lines, truncated })
        })
        .await
        .map_err(ServerError::io(&file))
    }

    pub(super) async fn crash_report(&self, id: Uuid, since: DateTime<Utc>) -> Option<String> {
        let record = self.record(id).await.ok()?;
        let layout = self.providers.get(&record.software).ok()?.profile().logs;
        let root = self.dir(id);
        ensure_inside(&root, &root.join(layout.reports))
            .await
            .ok()?;
        fs::blocking(move || {
            reports(&root, &layout, &Patterns::new(&layout))
                .filter(|report| report.at.timestamp() >= since.timestamp())
                .max_by_key(|report| report.at)
                .map(|report| report.path)
        })
        .await
    }
}

fn list(root: &Path, layout: &LogLayout, writing: bool) -> Vec<LogFile> {
    let patterns = Patterns::new(layout);
    let logs = entries(root, layout.logs).filter_map(|entry| {
        let current = entry.name == layout.current;
        if current && writing {
            return None;
        }
        let modified = entry.modified.with_timezone(&Local);
        let date = if current {
            modified.date_naive()
        } else {
            let name = patterns.log_name.captures(&entry.name)?;
            NaiveDate::parse_from_str(&name["date"], DATE).ok()?
        };
        let started = head(&root.join(layout.logs).join(&entry.name)).and_then(|head| {
            let line = head.lines().find_map(|line| patterns.time.captures(line))?;
            let time = NaiveTime::parse_from_str(&line["time"], LOG_TIME).ok()?;
            let at = local(date, time)?;
            if current && at > entry.modified {
                return local(date.checked_sub_days(Days::new(1))?, time);
            }
            Some(at)
        });
        Some(LogFile {
            path: entry.path,
            kind: LogKind::Log,
            at: started.unwrap_or(entry.modified),
            size: entry.size,
            cause: None,
        })
    });
    let mut files: Vec<LogFile> = logs.chain(reports(root, layout, &patterns)).collect();
    files.sort_unstable_by_key(|file| std::cmp::Reverse(file.at));
    files
}

fn reports(root: &Path, layout: &LogLayout, patterns: &Patterns) -> impl Iterator<Item = LogFile> {
    entries(root, layout.reports).filter_map(|entry| {
        let name = patterns.report_name.captures(&entry.name)?;
        let date = NaiveDate::parse_from_str(&name["date"], DATE).ok()?;
        let time = NaiveTime::parse_from_str(&name["time"], REPORT_TIME).ok()?;
        let cause = head(&root.join(layout.reports).join(&entry.name))
            .and_then(|head| Some(patterns.cause.captures(&head)?["cause"].to_owned()));
        Some(LogFile {
            path: entry.path,
            kind: LogKind::Crash,
            at: local(date, time).unwrap_or(entry.modified),
            size: entry.size,
            cause,
        })
    })
}

struct Entry {
    name: String,
    path: String,
    size: u64,
    modified: DateTime<Utc>,
}

fn entries(root: &Path, folder: &str) -> impl Iterator<Item = Entry> {
    std::fs::read_dir(root.join(folder))
        .into_iter()
        .flatten()
        .filter_map(move |entry| {
            let entry = entry.ok()?;
            let metadata = entry.metadata().ok()?;
            let name = entry.file_name().into_string().ok()?;
            metadata.is_file().then(|| {
                Some(Entry {
                    path: format!("{folder}/{name}"),
                    name,
                    size: metadata.len(),
                    modified: metadata.modified().ok()?.into(),
                })
            })?
        })
}

fn local(date: NaiveDate, time: NaiveTime) -> Option<DateTime<Utc>> {
    date.and_time(time)
        .and_local_timezone(Local)
        .earliest()
        .map(|at| at.to_utc())
}

fn open(path: &Path) -> io::Result<Box<dyn Read>> {
    let file = File::open(path)?;
    let compressed = path
        .extension()
        .is_some_and(|extension| extension == COMPRESSED);
    Ok(if compressed {
        Box::new(MultiGzDecoder::new(file))
    } else {
        Box::new(file)
    })
}

fn head(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    let read = open(path).ok()?.take(HEAD).read_to_end(&mut bytes);
    if let Err(error) = read {
        tracing::debug!(path = %path.display(), %error, "log read only in part");
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn tail(path: &Path) -> io::Result<(String, bool)> {
    let mut source = open(path)?;
    let mut bytes = Vec::new();
    let mut chunk = vec![0; CHUNK];
    let mut truncated = false;
    loop {
        let read = match source.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => read,
            Err(_) if !bytes.is_empty() => break,
            Err(error) => return Err(error),
        };
        bytes.extend_from_slice(&chunk[..read]);
        if bytes.len() > MAX_TEXT * 2 {
            bytes.drain(..bytes.len() - MAX_TEXT);
            truncated = true;
        }
    }
    if bytes.len() > MAX_TEXT {
        bytes.drain(..bytes.len() - MAX_TEXT);
        truncated = true;
    }
    if truncated && let Some(end) = bytes.iter().position(|byte| *byte == b'\n') {
        bytes.drain(..=end);
    }
    Ok((String::from_utf8_lossy(&bytes).into_owned(), truncated))
}

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("log patterns are valid")
}
