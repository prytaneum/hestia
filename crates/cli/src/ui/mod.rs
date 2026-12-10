//! Commands never print directly: they build `View`s and hand them here, and
//! this module owns the terminal.

mod cell;
pub(crate) mod components;
pub(crate) mod failure;
pub(crate) mod json;
pub(crate) mod markdown;
mod progress;
mod render;
pub(crate) mod session;
mod view;

use std::io::{IsTerminal, Write};
use std::sync::OnceLock;

use anyhow::{anyhow, bail, Result};
use client::proto::warning::WarningInfo;

pub use cell::Cell;
pub use components::PickerItem;
pub use progress::{ByteReporter, ProvisionReporter, Spinner};
pub use render::human_bytes;
pub use session::console::{Completions, ConsoleEvent, ConsoleLink};
pub use session::monitor::MonitorSample;
pub use view::View;

/// Widgets need stdin (keys) and stderr (drawing) to be terminals, and no
/// `--json`.
pub(crate) fn is_interactive() -> bool {
    static MODE: OnceLock<bool> = OnceLock::new();
    !json::active()
        && *MODE.get_or_init(|| std::io::stdin().is_terminal() && std::io::stderr().is_terminal())
}

/// [`is_interactive`] and stdout is a terminal. A piped stdout means results are
/// being consumed, so browse and attach go plain while argument prompts, which
/// draw on stderr, still ask.
pub(crate) fn interactive_output() -> bool {
    static MODE: OnceLock<bool> = OnceLock::new();
    is_interactive() && *MODE.get_or_init(|| std::io::stdout().is_terminal())
}

pub fn show(view: View) -> Result<()> {
    render::show(view)
}

pub fn show_warnings(warnings: &[WarningInfo]) -> Result<()> {
    for warning in warnings {
        if json::active() {
            json::warn_info(warning)?;
            continue;
        }
        show(View::warning(warning.to_string()))?;
        show(View::note(format!("  {}", warning.hint())))?;
    }
    Ok(())
}

fn refuse_json(session: &str) -> Result<()> {
    if json::active() {
        bail!("{session} is interactive and does not support --json");
    }
    Ok(())
}

fn require_choice(count: usize) -> Result<()> {
    if count == 0 {
        bail!("nothing to select");
    }
    if !is_interactive() {
        bail!("no interactive terminal; pass the choice as an argument");
    }
    Ok(())
}

fn cancelled<T>(choice: Option<T>) -> Result<T> {
    choice.ok_or_else(|| anyhow!("selection cancelled"))
}

pub fn select(prompt: &str, items: &[String]) -> Result<usize> {
    select_detailed(prompt, items, &[])
}

pub fn select_detailed(prompt: &str, items: &[String], details: &[String]) -> Result<usize> {
    require_choice(items.len())?;
    cancelled(session::run(
        session::prompt::SelectScreen::new(prompt, items, details),
        None,
    )?)
}

pub fn multi_select(prompt: &str, items: &[String]) -> Result<Vec<usize>> {
    require_choice(items.len())?;
    cancelled(session::run(
        session::prompt::MultiSelectScreen::new(prompt, items),
        None,
    )?)
}

/// Without an interactive terminal the default is returned.
pub fn input(text: &str, default: &str) -> Result<String> {
    if !is_interactive() {
        return Ok(default.to_string());
    }
    let label = match default.is_empty() {
        true => text.to_string(),
        false => format!("{text} [{default}]"),
    };
    let answer = prompt(&label)?;
    Ok(if answer.is_empty() {
        default.to_string()
    } else {
        answer
    })
}

pub fn pick(prompt: &str, items: Vec<PickerItem>) -> Result<usize> {
    require_choice(items.len())?;
    cancelled(session::run(
        session::prompt::PickerScreen::new(prompt, items),
        None,
    )?)
}

pub fn prompt(text: &str) -> Result<String> {
    if !is_interactive() {
        bail!("no interactive terminal");
    }
    eprint!("{text}: ");
    std::io::stderr().flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

/// Piped input is read as one line, so a script can pass the secret on stdin.
pub fn prompt_secret(text: &str) -> Result<String> {
    use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    use ratatui::crossterm::terminal::{disable_raw_mode, enable_raw_mode};

    if !std::io::stdin().is_terminal() {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        return Ok(line.trim_end_matches(['\r', '\n']).to_string());
    }
    eprint!("{text}: ");
    std::io::stderr().flush()?;
    enable_raw_mode()?;
    let mut secret = String::new();
    let outcome = loop {
        let key = match event::read() {
            Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => key,
            Ok(_) => continue,
            Err(error) => break Err(error.into()),
        };
        match key.code {
            KeyCode::Enter => break Ok(()),
            KeyCode::Esc => break Err(anyhow!("cancelled")),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                break Err(anyhow!("cancelled"))
            }
            KeyCode::Backspace => {
                secret.pop();
            }
            KeyCode::Char(c) => secret.push(c),
            _ => {}
        }
    };
    let _ = disable_raw_mode();
    eprintln!();
    outcome.map(|()| secret)
}

pub fn prompt_confirm(text: &str) -> Result<bool> {
    let answer = prompt(&format!("{text} [y/N]"))?;
    Ok(matches!(answer.to_lowercase().as_str(), "y" | "yes"))
}

pub fn prompt_select(text: &str, items: &[String]) -> Result<usize> {
    require_choice(items.len())?;
    eprintln!("{text}:");
    for (index, item) in items.iter().enumerate() {
        eprintln!("  {}. {item}", index + 1);
    }
    loop {
        let answer = prompt(&format!("1-{}", items.len()))?;
        if answer.is_empty() {
            bail!("selection cancelled");
        }
        match answer.parse::<usize>() {
            Ok(n) if (1..=items.len()).contains(&n) => return Ok(n - 1),
            _ => eprintln!("enter a number between 1 and {}", items.len()),
        }
    }
}

/// Errors on any other answer, so callers can add the flag to pass instead.
pub fn confirm(text: &str, yes: &str, no: &str) -> Result<bool> {
    let answer = prompt(&format!("{text} [y: {yes} / n: {no}]"))?;
    match answer.to_lowercase().as_str() {
        "y" | "yes" => Ok(true),
        "n" | "no" => Ok(false),
        _ => bail!("cancelled"),
    }
}

/// Blocks until detach or a `Closed` event, whose message it returns.
pub fn console(
    title: &str,
    backfill: Vec<String>,
    events: tokio::sync::mpsc::UnboundedReceiver<ConsoleEvent>,
    link: ConsoleLink,
) -> Result<Option<String>> {
    refuse_json("the console")?;
    if !is_interactive() {
        bail!("no interactive terminal");
    }
    session::run(
        session::console::ConsoleScreen::new(title, backfill, link),
        Some(events),
    )
}

pub fn monitor(
    title: &str,
    samples: tokio::sync::mpsc::UnboundedReceiver<Option<MonitorSample>>,
) -> Result<()> {
    refuse_json("the monitor")?;
    if !is_interactive() {
        bail!("no interactive terminal");
    }
    session::run(session::monitor::MonitorScreen::new(title), Some(samples))
}
