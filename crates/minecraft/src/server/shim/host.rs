use std::io;
use std::net::Ipv4Addr;
use std::process::ExitStatus;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader, BufWriter};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, broadcast, mpsc};
use uuid::Uuid;

use super::journal::Journal;
use super::players::PlayerTracker;
use super::protocol::{CommandOutcome, Event, Order, Record, Report, Request, decode, send};
use crate::core::fs;
use crate::process::{GameChild, Runner, RunningMarker, Secrets, capture};

const ATTACH_TIMEOUT: Duration = Duration::from_secs(5);
const DRAIN_TIMEOUT: Duration = Duration::from_secs(2);
const LINGER: Duration = Duration::from_secs(10);
const PENDING_REPLIES: usize = 64;
const SUGGESTIONS: &str = "\u{1}hestia:suggestions ";
const RAN: &str = "\u{1}hestia:ran ";

struct Host {
    listener: TcpListener,
    token: Uuid,
    stop: String,
    request: Option<String>,
    journal: Arc<Journal>,
    requests: mpsc::UnboundedSender<Request>,
    replies: broadcast::Sender<Event>,
    collected: Arc<Notify>,
}

pub async fn host(runner: &dyn Runner) -> io::Result<()> {
    let mut order = Vec::new();
    tokio::io::stdin().read_to_end(&mut order).await?;
    let order: Order = serde_json::from_slice(&order)?;

    let players = order.players.as_ref().and_then(|lines| {
        PlayerTracker::new(lines)
            .inspect_err(|error| tracing::warn!(%error, "players are not tracked"))
            .ok()
    });
    let (sender, requests) = mpsc::unbounded_channel();
    let host = Host {
        listener: TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?,
        token: Uuid::new_v4(),
        stop: order.stop.clone(),
        request: order.request.clone(),
        journal: Arc::new(Journal::new(order.ready.clone(), players)),
        requests: sender,
        replies: broadcast::Sender::new(PENDING_REPLIES),
        collected: Arc::new(Notify::new()),
    };
    let record = Record {
        port: host.listener.local_addr()?.port(),
        token: host.token,
        stop: order.stop.clone(),
        process: None,
        exited_cleanly: None,
    };
    let opened = open(&order, record, runner).await;
    let report: Report = match &opened {
        Ok((_, record)) => Ok(record.clone()),
        Err(error) => Err(error.to_string()),
    };
    let mut stdout = tokio::io::stdout();
    let _ = send(&mut stdout, &report).await;
    let _ = stdout.flush().await;

    let (mut child, mut record) = opened?;
    let status = host.supervise(child.as_mut(), requests).await?;
    tracing::info!(%status, "server process exited");
    record.exited_cleanly = Some(status.success());
    if let Err(error) = save(&order, &record).await {
        tracing::warn!(%error, "failed to record how the server exited");
    }
    host.journal.exited(status.code());
    let _ = tokio::time::timeout(LINGER, host.until_collected()).await;
    Ok(())
}

async fn open(
    order: &Order,
    mut record: Record,
    runner: &dyn Runner,
) -> io::Result<(Box<dyn GameChild>, Record)> {
    let mut child = runner.spawn(order.spec.clone(), &Secrets::default())?;
    if let Some(pid) = child.pid() {
        record.process = Some(RunningMarker::new(pid, order.spec.memory_max).await);
    }
    if let Err(error) = save(order, &record).await {
        let _ = child.kill().await;
        return Err(error);
    }
    Ok((child, record))
}

async fn save(order: &Order, record: &Record) -> io::Result<()> {
    fs::write_private(&order.record, &serde_json::to_vec(record)?).await
}

impl Host {
    async fn supervise(
        &self,
        child: &mut dyn GameChild,
        mut requests: mpsc::UnboundedReceiver<Request>,
    ) -> io::Result<ExitStatus> {
        let (commands, pending) = mpsc::unbounded_channel();
        if let Some(stdin) = child.take_stdin() {
            tokio::spawn(write_commands(stdin, pending));
        }
        let mut lines = capture(child, &Arc::new(Secrets::default()));

        let status = loop {
            tokio::select! {
                Ok((client, _)) = self.listener.accept() => self.welcome(client),
                Some((_, line)) = lines.recv() => self.output(line),
                Some(request) = requests.recv() => match request {
                    Request::Input { at, text, confirm } => match &self.request {
                        Some(request) if confirm => {
                            let _ = commands.send(format!("{request} run {at} {text}|"));
                            self.journal.input(at, text);
                        }
                        _ => {
                            self.input(&commands, at, text);
                            if confirm {
                                let outcome = CommandOutcome::Unsupported;
                                let _ = self.replies.send(Event::Ran { at, outcome });
                            }
                        }
                    },
                    Request::Stop { at } => self.input(&commands, at, self.stop.clone()),
                    Request::Complete { id, text } => match &self.request {
                        Some(request) => {
                            let _ = commands.send(format!("{request} complete {id} {text}|"));
                        }
                        None => {
                            let _ = self.replies.send(Event::Suggestions {
                                id,
                                start: 0,
                                values: Vec::new(),
                            });
                        }
                    },
                    Request::Kill => {
                        let _ = child.kill().await;
                    }
                    Request::Attach(_) => {}
                },
                status = child.wait() => break status?,
            }
        };
        let _ = tokio::time::timeout(DRAIN_TIMEOUT, async {
            while let Some((_, line)) = lines.recv().await {
                self.output(line);
            }
        })
        .await;
        Ok(status)
    }

    fn input(&self, commands: &mpsc::UnboundedSender<String>, at: u64, text: String) {
        self.journal.input(at, text.clone());
        let _ = commands.send(text);
    }

    fn output(&self, line: String) {
        match suggestions(&line).or_else(|| ran(&line)) {
            Some(reply) => {
                let _ = self.replies.send(reply);
            }
            None => self.journal.output(line),
        }
    }

    async fn until_collected(&self) {
        loop {
            tokio::select! {
                Ok((client, _)) = self.listener.accept() => self.welcome(client),
                () = self.collected.notified() => return,
            }
        }
    }

    fn welcome(&self, client: TcpStream) {
        let (token, journal) = (self.token, self.journal.clone());
        let (requests, collected) = (self.requests.clone(), self.collected.clone());
        let replies = self.replies.subscribe();
        tokio::spawn(async move {
            if let Ok(true) = serve(client, token, &journal, &requests, replies).await {
                collected.notify_one();
            }
        });
    }
}

async fn serve(
    client: TcpStream,
    token: Uuid,
    journal: &Journal,
    requests: &mpsc::UnboundedSender<Request>,
    mut replies: broadcast::Receiver<Event>,
) -> io::Result<bool> {
    client.set_nodelay(true)?;
    let (reader, writer) = client.into_split();
    let mut writer = BufWriter::new(writer);
    let mut incoming = BufReader::new(reader).lines();
    let hello = tokio::time::timeout(ATTACH_TIMEOUT, incoming.next_line()).await??;
    let Some(hello) = hello else {
        return Ok(false);
    };
    if decode::<Request>(&hello)? != Request::Attach(token) {
        return Ok(false);
    }
    send(&mut writer, &Event::Attached).await?;

    let mut changed = journal.watch();
    let (mut cursor, mut replayed, mut announced) = (0, false, false);
    let mut online = None;
    loop {
        let batch = journal.after(cursor);
        cursor = batch.next;
        if batch.ready && !announced {
            announced = true;
            send(&mut writer, &Event::Ready).await?;
        }
        if online != batch.online {
            online = batch.online;
            if let Some(online) = &online {
                send(&mut writer, &Event::Players(online.clone())).await?;
            }
        }
        for event in &batch.events {
            if !(replayed && matches!(event, Event::Input { .. })) {
                send(&mut writer, event).await?;
            }
        }
        replayed = true;
        if let Some(code) = batch.exit {
            send(&mut writer, &Event::Exited(code)).await?;
            writer.shutdown().await?;
            while let Ok(Some(_)) = incoming.next_line().await {}
            return Ok(true);
        }
        writer.flush().await?;
        tokio::select! {
            _ = changed.changed() => {}
            Ok(reply) = replies.recv() => send(&mut writer, &reply).await?,
            line = incoming.next_line() => match line? {
                Some(line) => {
                    if let Ok(request) = decode(&line) {
                        let _ = requests.send(request);
                    }
                }
                None => return Ok(false),
            },
        }
    }
}

fn suggestions(line: &str) -> Option<Event> {
    let mut parts = line.strip_prefix(SUGGESTIONS)?.split('\t');
    let (id, start) = parts.next()?.split_once(' ')?;
    Some(Event::Suggestions {
        id: id.parse().ok()?,
        start: start.parse().ok()?,
        values: parts.map(str::to_owned).collect(),
    })
}

fn ran(line: &str) -> Option<Event> {
    let (at, answer) = line.strip_prefix(RAN)?.split_once(' ')?;
    let (outcome, reason) = answer.split_once(' ').unwrap_or((answer, ""));
    Some(Event::Ran {
        at: at.parse().ok()?,
        outcome: match outcome {
            "done" => CommandOutcome::Done,
            "refused" => CommandOutcome::Refused(reason.to_owned()),
            "unsupported" => CommandOutcome::Unsupported,
            _ => CommandOutcome::Unknown,
        },
    })
}

async fn write_commands(
    mut stdin: Box<dyn AsyncWrite + Send + Unpin>,
    mut commands: mpsc::UnboundedReceiver<String>,
) {
    while let Some(command) = commands.recv().await {
        let written = async {
            stdin.write_all(format!("{command}\n").as_bytes()).await?;
            stdin.flush().await
        };
        if written.await.is_err() {
            return;
        }
    }
}
