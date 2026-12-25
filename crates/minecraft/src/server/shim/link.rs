use std::io::{self, ErrorKind};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

#[cfg(windows)]
use common::process::CREATE_NO_WINDOW;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::process::Command;
use uuid::Uuid;

use super::protocol::{Event, Order, Record, Report, Request, decode, send};
use crate::core::fs;
use crate::process::RunningMarker;
use crate::server::provider::Launch;

const ATTACH_TIMEOUT: Duration = Duration::from_secs(5);
const RECORD_EXTENSION: &str = "json";

#[derive(Debug, Clone)]
pub struct Shims {
    pub program: PathBuf,
    pub argument: &'static str,
    pub records: PathBuf,
}

impl Shims {
    pub(in crate::server) async fn launch(
        &self,
        id: Uuid,
        launch: Launch,
        request: Option<&str>,
    ) -> io::Result<Link> {
        let order = serde_json::to_vec(&Order {
            spec: launch.spec,
            ready: launch.ready,
            stop: launch.stop,
            request: request.map(str::to_owned),
            players: launch.players,
            record: self.record(id),
        })?;
        let mut command = Command::new(&self.program);
        command
            .arg(self.argument)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);
        #[cfg(unix)]
        command.process_group(0);

        let mut shim = command.spawn()?;
        tracing::info!(pid = ?shim.id(), "shim spawned");
        let (Some(mut stdin), Some(stdout)) = (shim.stdin.take(), shim.stdout.take()) else {
            return Err(ErrorKind::BrokenPipe.into());
        };
        stdin.write_all(&order).await?;
        drop(stdin);
        let report = BufReader::new(stdout)
            .lines()
            .next_line()
            .await?
            .ok_or(ErrorKind::UnexpectedEof)?;
        let record = decode::<Report>(&report)?.map_err(io::Error::other)?;
        Link::open(&record).await
    }

    pub(in crate::server) async fn previous(&self, id: Uuid) -> Previous {
        let Some(record) = self.read(id).await else {
            return Previous::None;
        };
        let error = match Link::open(&record).await {
            Ok(link) => return Previous::Running(link),
            Err(error) => error,
        };
        let record = self.read(id).await.unwrap_or(record);
        if let Some(clean) = record.exited_cleanly {
            return Previous::Ended { clean };
        }
        match record.process {
            Some(process) if process.alive().await => Previous::Unreachable(error),
            _ => Previous::Ended { clean: false },
        }
    }

    pub(in crate::server) async fn recorded(&self) -> io::Result<Vec<Uuid>> {
        let mut entries = match tokio::fs::read_dir(&self.records).await {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries?,
        };
        let mut ids = Vec::new();
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().is_some_and(|it| it == RECORD_EXTENSION)
                && let Some(id) = path.file_stem().and_then(|stem| stem.to_str())
                && let Ok(id) = id.parse()
            {
                ids.push(id);
            }
        }
        Ok(ids)
    }

    pub(in crate::server) async fn forget(&self, id: Uuid) {
        let record = self.record(id);
        if let Err(error) = tokio::fs::remove_file(&record).await
            && error.kind() != ErrorKind::NotFound
        {
            tracing::warn!(path = %record.display(), %error, "failed to remove shim record");
        }
    }

    async fn read(&self, id: Uuid) -> Option<Record> {
        fs::read_json(&self.record(id)).await
    }

    fn record(&self, id: Uuid) -> PathBuf {
        self.records.join(format!("{id}.{RECORD_EXTENSION}"))
    }
}

pub(in crate::server) enum Previous {
    None,
    Running(Link),
    Unreachable(io::Error),
    Ended { clean: bool },
}

pub(in crate::server) struct Link {
    events: Lines<BufReader<OwnedReadHalf>>,
    requests: OwnedWriteHalf,
    pub stop: String,
    pub process: Option<RunningMarker>,
}

impl Link {
    async fn open(record: &Record) -> io::Result<Self> {
        tokio::time::timeout(ATTACH_TIMEOUT, async {
            let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, record.port)).await?;
            stream.set_nodelay(true)?;
            let (reader, requests) = stream.into_split();
            let mut link = Self {
                events: BufReader::new(reader).lines(),
                requests,
                stop: record.stop.clone(),
                process: record.process.clone(),
            };
            link.send(&Request::Attach(record.token)).await?;
            match link.next().await? {
                Event::Attached => Ok(link),
                _ => Err(ErrorKind::InvalidData.into()),
            }
        })
        .await?
    }

    pub async fn next(&mut self) -> io::Result<Event> {
        loop {
            let line = self.events.next_line().await?;
            match decode(&line.ok_or(ErrorKind::UnexpectedEof)?) {
                Ok(event) => return Ok(event),
                Err(error) => tracing::debug!(%error, "ignoring an unknown shim event"),
            }
        }
    }

    pub async fn send(&mut self, request: &Request) -> io::Result<()> {
        send(&mut self.requests, request).await
    }
}
