use std::io;
use std::sync::mpsc as sync;
use std::thread;
use std::time::Duration;

use anstream::ColorChoice;
use anstream::adapter::strip_str;
use rustyline::completion::Completer;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::history::DefaultHistory;
use rustyline::validate::Validator;
use rustyline::{CompletionType, Config, Context, Editor, ExternalPrinter, Helper};
use tokio::sync::mpsc;

const PROMPT: &str = "> ";
const COMPLETION_TIMEOUT: Duration = Duration::from_secs(4);

pub enum Input {
    Line(String),
    Complete(Completion),
}

pub struct Completion {
    pub text: String,
    reply: sync::Sender<(usize, Vec<String>)>,
}

impl Completion {
    pub fn answer(self, start: usize, values: Vec<String>) {
        let _ = self.reply.send((start, values));
    }
}

pub struct Prompt {
    inputs: mpsc::UnboundedReceiver<Input>,
    printer: Box<dyn ExternalPrinter + Send>,
    plain: bool,
}

impl Prompt {
    pub fn open(history: Vec<String>, last: &'static str) -> io::Result<Self> {
        let (ready, opened) = sync::channel();
        let (sender, inputs) = mpsc::unbounded_channel();
        thread::spawn(move || {
            let mut editor = match editor(sender.clone()) {
                Ok((editor, printer)) => {
                    let _ = ready.send(Ok(printer));
                    editor
                }
                Err(error) => {
                    let _ = ready.send(Err(error));
                    return;
                }
            };
            for line in history {
                let _ = editor.add_history_entry(line);
            }
            while let Ok(line) = editor.readline(PROMPT) {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let _ = editor.add_history_entry(line);
                if sender.send(Input::Line(line.to_owned())).is_err() || line == last {
                    return;
                }
            }
        });
        let printer = opened.recv().map_err(io::Error::other)??;
        Ok(Self {
            inputs,
            printer,
            plain: anstream::AutoStream::choice(&io::stdout()) == ColorChoice::Never,
        })
    }

    pub async fn input(&mut self) -> Option<Input> {
        self.inputs.recv().await
    }

    pub fn print(&mut self, text: &str) {
        let text = if self.plain {
            format!("{}\n", strip_str(text))
        } else {
            format!("{text}\n")
        };
        let _ = self.printer.print(text);
    }
}

struct Assistant {
    requests: mpsc::UnboundedSender<Input>,
}

impl Completer for Assistant {
    type Candidate = String;

    fn complete(
        &self,
        line: &str,
        cursor: usize,
        _: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<String>)> {
        let (reply, answer) = sync::channel();
        let _ = self.requests.send(Input::Complete(Completion {
            text: line[..cursor].to_owned(),
            reply,
        }));
        Ok(answer
            .recv_timeout(COMPLETION_TIMEOUT)
            .unwrap_or((cursor, Vec::new())))
    }
}

impl Hinter for Assistant {
    type Hint = String;
}

impl Highlighter for Assistant {}

impl Validator for Assistant {}

impl Helper for Assistant {}

type Opened = (
    Editor<Assistant, DefaultHistory>,
    Box<dyn ExternalPrinter + Send>,
);

fn editor(requests: mpsc::UnboundedSender<Input>) -> io::Result<Opened> {
    let config = Config::builder()
        .completion_type(CompletionType::List)
        .build();
    let mut editor = Editor::with_config(config).map_err(io::Error::other)?;
    editor.set_helper(Some(Assistant { requests }));
    let printer = editor.create_external_printer().map_err(io::Error::other)?;
    Ok((editor, Box::new(printer)))
}
