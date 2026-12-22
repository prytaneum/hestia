use std::io::{IsTerminal, stdin, stdout};
use std::time::Duration;

use api::servers::{ConsoleEvent, ConsoleRequest, LogSource, Logs, OpenConsole};
use client::{Client, ClientError, Connection};

use super::{is_over, state};
use crate::app::App;
use crate::ui::{Completion, Input, Prompt, log_line, usage_error};

const HISTORY_LINES: u32 = 200;
const RECONNECT_DELAY: Duration = Duration::from_secs(2);
const STOP: &str = "stop";

enum End {
    Left,
    Lost,
}

pub async fn run(app: &App, server: String) -> Result<(), ClientError> {
    if !stdin().is_terminal() || !stdout().is_terminal() {
        usage_error(
            "the console needs a terminal, use `hestia server exec` and `hestia server logs`",
        );
    }
    let client = app.client()?;
    let mut route = OpenConsole {
        server,
        after: None,
        tail: Some(HISTORY_LINES),
    };
    let mut connection = client.open(&route).await?;
    let logs = loop {
        if let ConsoleEvent::Logs(logs) = connection.next().await? {
            break logs;
        }
    };
    let mut console = Console::open(&logs)?;
    console.prompt.print(&format!(
        "{} is {}, press Ctrl+D to leave the console without stopping it",
        route.server,
        state(&logs.status)
    ));
    loop {
        match console.attend(connection).await? {
            End::Left => return Ok(()),
            End::Lost if console.stopping => {
                console.prompt.print("Connection lost");
                return Ok(());
            }
            End::Lost => {}
        }
        console.prompt.print("Connection lost, reconnecting...");
        route.after = Some(console.next);
        connection = match console.reconnect(&client, &route).await? {
            Some(connection) => connection,
            None => return Ok(()),
        };
        console.prompt.print("Reconnected");
    }
}

struct Console {
    prompt: Prompt,
    next: u64,
    echoed: Option<u64>,
    stopping: bool,
    asked: u64,
    completion: Option<Completion>,
}

impl Console {
    fn open(logs: &Logs) -> Result<Self, ClientError> {
        let history = logs
            .lines
            .iter()
            .filter(|line| line.source == LogSource::Command)
            .map(|line| line.text.clone())
            .collect();
        let prompt = Prompt::open(history, STOP).map_err(|source| ClientError::Io {
            target: "terminal".to_owned(),
            source,
        })?;
        let mut console = Self {
            prompt,
            next: logs.next,
            echoed: None,
            stopping: false,
            asked: 0,
            completion: None,
        };
        console.show(logs);
        Ok(console)
    }

    async fn attend(
        &mut self,
        mut connection: Connection<OpenConsole>,
    ) -> Result<End, ClientError> {
        loop {
            tokio::select! {
                event = connection.next() => match event {
                    Ok(event) => if self.receive(event)? {
                        return Ok(End::Left);
                    },
                    Err(_) => return Ok(End::Lost),
                },
                input = self.prompt.input(), if !self.stopping => {
                    let Some(input) = input else {
                        return Ok(End::Left);
                    };
                    if connection.send(&self.request(input)).await.is_err() {
                        return Ok(End::Lost);
                    }
                }
            }
        }
    }

    async fn reconnect(
        &mut self,
        client: &Client,
        route: &OpenConsole,
    ) -> Result<Option<Connection<OpenConsole>>, ClientError> {
        self.completion = None;
        loop {
            match client.open(route).await {
                Ok(connection) => return Ok(Some(connection)),
                Err(error @ (ClientError::Daemon { .. } | ClientError::NotPaired(_))) => {
                    return Err(error);
                }
                Err(_) => {}
            }
            let retry = tokio::time::sleep(RECONNECT_DELAY);
            tokio::pin!(retry);
            loop {
                tokio::select! {
                    () = &mut retry => break,
                    input = self.prompt.input() => match input {
                        None => return Ok(None),
                        Some(Input::Line(line)) if line == STOP => return Ok(None),
                        Some(Input::Line(_)) => self.prompt.print("Not connected, command not sent"),
                        Some(Input::Complete(_)) => {}
                    }
                }
            }
        }
    }

    fn request(&mut self, input: Input) -> ConsoleRequest {
        match input {
            Input::Line(command) => {
                self.stopping = command == STOP;
                ConsoleRequest::Command { command }
            }
            Input::Complete(completion) => {
                self.asked += 1;
                let text = completion.text.clone();
                self.completion = Some(completion);
                ConsoleRequest::Complete {
                    id: self.asked,
                    text,
                }
            }
        }
    }

    fn receive(&mut self, event: ConsoleEvent) -> Result<bool, ClientError> {
        match event {
            ConsoleEvent::Logs(logs) => {
                self.show(&logs);
                return Ok(self.stopping && is_over(&logs.status));
            }
            ConsoleEvent::Sent(sent) => self.echoed = Some(sent.next - 1),
            ConsoleEvent::Rejected { error } if self.stopping => {
                return Err(ClientError::Daemon { payload: error });
            }
            ConsoleEvent::Rejected { error } => self.prompt.print(&error.detail),
            ConsoleEvent::Suggestions { id, start, values } if id == self.asked => {
                if let Some(completion) = self.completion.take() {
                    let start = byte_offset(&completion.text, start);
                    completion.answer(start, values);
                }
            }
            ConsoleEvent::Suggestions { .. } => {}
        }
        Ok(false)
    }

    fn show(&mut self, logs: &Logs) {
        self.next = logs.next;
        let lines: Vec<String> = logs
            .lines
            .iter()
            .filter(|line| Some(line.position) != self.echoed)
            .map(log_line)
            .collect();
        if !lines.is_empty() {
            self.prompt.print(&lines.join("\n"));
        }
    }
}

fn byte_offset(text: &str, utf16: u32) -> usize {
    let mut units = 0;
    text.char_indices()
        .find(|(_, c)| {
            let reached = units >= utf16 as usize;
            units += c.len_utf16();
            reached
        })
        .map_or(text.len(), |(index, _)| index)
}
