pub mod console;
pub mod monitor;
pub mod pager;
pub mod prompt;
mod terminal;

use std::io;
use std::time::Duration;

use anyhow::Result;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent,
};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal};
use tokio::sync::mpsc::error::TryRecvError;
use tokio::sync::mpsc::UnboundedReceiver;

pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;

const POLL: Duration = Duration::from_millis(50);

pub enum Flow<T> {
    Continue,
    Done(T),
}

/// `Event` is what an async driver injects, [`std::convert::Infallible`] for a
/// screen that only takes input.
pub trait Screen {
    type Event;
    type Outcome;

    fn draw(&mut self, frame: &mut Frame);

    fn on_key(&mut self, key: KeyEvent) -> Flow<Self::Outcome>;

    fn on_mouse(&mut self, _mouse: MouseEvent) -> Flow<Self::Outcome> {
        Flow::Continue
    }

    fn on_event(&mut self, _event: Self::Event) -> Flow<Self::Outcome> {
        Flow::Continue
    }

    /// Runs once per poll interval; `true` requests a redraw.
    fn tick(&mut self) -> bool {
        false
    }

    fn wants_mouse(&self) -> bool {
        false
    }
}

/// Blocking: async code that feeds the event channel calls [`run_async`].
pub fn run<S: Screen>(
    mut screen: S,
    events: Option<UnboundedReceiver<S::Event>>,
) -> Result<S::Outcome> {
    let _guard = terminal::TerminalGuard::acquire(screen.wants_mouse())?;
    drive(&mut screen, events)
}

pub async fn run_async<S>(
    screen: S,
    events: Option<UnboundedReceiver<S::Event>>,
) -> Result<S::Outcome>
where
    S: Screen + Send + 'static,
    S::Event: Send + 'static,
    S::Outcome: Send + 'static,
{
    tokio::task::spawn_blocking(move || run(screen, events)).await?
}

fn drive<S: Screen>(
    screen: &mut S,
    mut events: Option<UnboundedReceiver<S::Event>>,
) -> Result<S::Outcome> {
    let writer = io::BufWriter::with_capacity(64 * 1024, io::stderr());
    let mut terminal = Terminal::new(CrosstermBackend::new(writer))?;
    let mut dirty = true;
    loop {
        let mut disconnected = false;
        if let Some(receiver) = events.as_mut() {
            loop {
                match receiver.try_recv() {
                    Ok(event) => {
                        dirty = true;
                        if let Flow::Done(outcome) = screen.on_event(event) {
                            return Ok(outcome);
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected {
            events = None;
        }
        if screen.tick() {
            dirty = true;
        }
        if dirty {
            terminal.draw(|frame| {
                let area = frame.area();
                if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
                    draw_too_small(frame, area);
                } else {
                    screen.draw(frame);
                }
            })?;
            dirty = false;
        }
        if !event::poll(POLL)? {
            continue;
        }
        loop {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if let Flow::Done(outcome) = screen.on_key(key) {
                        return Ok(outcome);
                    }
                }
                Event::Mouse(mouse) => {
                    if let Flow::Done(outcome) = screen.on_mouse(mouse) {
                        return Ok(outcome);
                    }
                }
                _ => {}
            }
            dirty = true;
            if !event::poll(Duration::ZERO)? {
                break;
            }
        }
    }
}

/// For list screens only: one that takes text input needs `q` itself.
pub fn is_cancel(key: &KeyEvent) -> bool {
    matches!(key.code, KeyCode::Esc | KeyCode::Char('q'))
        || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
}

pub(super) fn log_header(frame: &mut Frame, area: Rect, title: &str, scroll: usize, actions: &str) {
    let hint = if scroll > 0 {
        format!("scrolled ↑{scroll} · ↓ follows")
    } else {
        actions.to_string()
    };
    let hint = Span::styled(hint, Style::default().fg(Color::DarkGray));
    let [title_area, hint_area] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(hint.width() as u16)])
            .areas(area);
    frame.render_widget(
        Paragraph::new(Span::styled(
            title.to_string(),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        title_area,
    );
    frame.render_widget(Paragraph::new(hint), hint_area);
}

fn draw_too_small(frame: &mut Frame, area: Rect) {
    let rows = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .split(area);
    frame.render_widget(
        Paragraph::new(Line::styled(
            format!("terminal too small — need {MIN_WIDTH}×{MIN_HEIGHT}"),
            Style::default().fg(Color::Yellow),
        ))
        .centered(),
        rows[1],
    );
}
