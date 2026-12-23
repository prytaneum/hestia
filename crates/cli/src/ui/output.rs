use std::fmt::Display;
use std::io::{self, ErrorKind, IsTerminal, Write};
use std::process::{ExitCode, exit};

use api::protocol::ErrorEnvelope;
use chrono::{DateTime, Local, Utc};
use clap::builder::styling::{AnsiColor, Style};
use client::ClientError;
use common::error::ErrorPayload;
use console::Term;
use serde::Serialize;

use super::Progress;

const ERROR: Style = AnsiColor::Red.on_default().bold();
const HINT: Style = AnsiColor::Cyan.on_default().bold();
const USAGE_EXIT_CODE: i32 = 2;

#[derive(Debug, Clone, Copy)]
pub struct Output {
    json: bool,
}

impl Output {
    pub fn new(json: bool) -> Self {
        Self { json }
    }

    pub fn show<T: Serialize, D: Display>(
        &self,
        value: &T,
        text: impl FnOnce(&T) -> D,
    ) -> Result<(), ClientError> {
        let content = if self.json {
            serde_json::to_string_pretty(value)?
        } else {
            text(value).to_string()
        };
        print(&content)
    }

    pub fn line<T: Serialize, D: Display>(
        &self,
        value: &T,
        text: impl FnOnce(&T) -> D,
    ) -> Result<(), ClientError> {
        let content = if self.json {
            serde_json::to_string(value)?
        } else {
            text(value).to_string()
        };
        print(&content)
    }

    pub fn live<T: Serialize, D: Display>(
        &self,
        value: &T,
        redraw: bool,
        text: impl FnOnce(&T) -> D,
    ) -> Result<bool, ClientError> {
        let content = if self.json {
            serde_json::to_string(value)?
        } else {
            text(value).to_string()
        };
        if redraw && !self.json {
            Term::stdout().clear_screen().map_err(stdout_failed)?;
        }
        write(&content)
    }

    pub fn note(&self, message: impl Display) {
        if !self.json {
            diagnostic(message);
        }
    }

    pub fn progress(&self) -> Progress {
        Progress::new(*self, !self.json && io::stderr().is_terminal())
    }

    pub fn fail(&self, error: &ClientError, message: &str, hint: Option<&str>) -> ExitCode {
        if self.json {
            let envelope = ErrorEnvelope {
                error: ErrorPayload::of(error),
            };
            diagnostic(serde_json::to_string_pretty(&envelope).unwrap_or_default());
        } else {
            diagnostic(format_args!("{ERROR}error:{ERROR:#} {message}"));
            if let Some(hint) = hint {
                diagnostic(format_args!("{HINT}hint:{HINT:#} {hint}"));
            }
        }
        ExitCode::FAILURE
    }
}

fn print(content: &str) -> Result<(), ClientError> {
    write(content).map(|_| ())
}

fn write(content: &str) -> Result<bool, ClientError> {
    match writeln!(anstream::stdout(), "{content}") {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(false),
        Err(error) => Err(stdout_failed(error)),
    }
}

fn stdout_failed(source: io::Error) -> ClientError {
    ClientError::Io {
        target: "stdout".to_owned(),
        source,
    }
}

pub fn usage_error(message: impl Display) -> ! {
    diagnostic(format_args!("{ERROR}error:{ERROR:#} {message}"));
    exit(USAGE_EXIT_CODE)
}

pub fn diagnostic(message: impl Display) {
    let _ = writeln!(anstream::stderr(), "{message}");
}

pub fn date(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}
