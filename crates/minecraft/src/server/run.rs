use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use common::error::ErrorPayload;
use common::text::label;
use uuid::Uuid;

use super::logs::LogReader;
use super::pack::PackInstall;
use super::provider::{Launch, Setup};
use super::session::{Requests, Session};
use super::shim::{Event, Link, Previous};
use super::{LogQuery, Logs, Server, ServerError, ServerManager, ServerStatus, Suggestions};

const INSTALLED: &str = "Server installed";
const INSTALL_CANCELLED: &str = "Install cancelled";
const ENDED_UNSEEN: &str = "The server ended while Hestia wasn't connected to it";
const STOPPED: &str = "Server stopped";
const STILL_RUNNING: &str = "Waiting for the previous run to save and stop";
const COMPLETION_TIMEOUT: Duration = Duration::from_secs(3);
const STABLE_RUN: Duration = Duration::from_secs(60);
const RESTART_DELAY: Duration = Duration::from_secs(10);
const RECOVERY_POLL: Duration = Duration::from_secs(1);
pub(super) const MAX_COMMAND_CHARS: usize = 32_000;
const COPY_GRACE: Duration = Duration::from_secs(10);
const SHUTDOWN_GRACE: Duration = Duration::from_secs(90);

impl ServerManager {
    #[tracing::instrument(skip(self))]
    pub async fn start(self: &Arc<Self>, server: &str) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        self.launch(record.id).await?;
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip(self))]
    pub async fn install(self: &Arc<Self>, server: &str) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        drop(self.hold(record.id).await?);
        let (session, requests) = self.claim(record.id, Session::install)?;
        self.spawn_install(record.id, session, requests, None);
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip(self))]
    pub async fn restart(self: &Arc<Self>, server: &str) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        let (_, active) = self.claim(record.id, |session| session.restart())?;
        if active {
            self.db.servers().set_should_run(&record.id, true).await?;
        } else {
            self.launch(record.id).await?;
        }
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip_all)]
    pub async fn restore(self: &Arc<Self>) -> Result<(), ServerError> {
        self.recover_dirs().await;
        let shims = &self.shims;
        let wanted = self.db.servers().should_run().await?;
        let recorded = shims.recorded().await;
        let unwanted = recorded
            .map_err(ServerError::io(&shims.records))?
            .into_iter()
            .filter(|id| !wanted.contains(id));
        for id in unwanted.chain(wanted.iter().copied()) {
            let wanted = wanted.contains(&id);
            let link = match shims.previous(id).await {
                Previous::Running(link) => {
                    tracing::info!(%id, "reattached to a running server");
                    Some(link)
                }
                Previous::Ended { clean } if clean || !wanted => {
                    tracing::info!(%id, clean, "server ended while the daemon was down");
                    shims.forget(id).await;
                    self.settle(id).await;
                    continue;
                }
                Previous::Unreachable(error) if !wanted => {
                    tracing::warn!(%id, %error, "cannot reach the shim of a stopping server");
                    continue;
                }
                _ => None,
            };
            let (session, requests) = self.claim(id, Session::begin)?;
            self.spawn(id, session, requests, link);
        }
        self.recover_backups().await
    }

    #[tracing::instrument(skip(self))]
    pub async fn stop(&self, server: &str) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        self.session(record.id).stop()?;
        self.settle(record.id).await;
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip(self))]
    pub async fn kill(&self, server: &str) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        self.session(record.id).kill()?;
        self.settle(record.id).await;
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip_all)]
    pub async fn command(&self, server: &str, command: &str) -> Result<u64, ServerError> {
        let record = self.find(server).await?;
        let command = label(command, MAX_COMMAND_CHARS).ok_or(ServerError::InvalidCommand)?;
        self.session(record.id).command(command)
    }

    pub async fn complete(&self, server: &str, text: String) -> Result<Suggestions, ServerError> {
        let record = self.find(server).await?;
        if text.chars().count() > MAX_COMMAND_CHARS || text.contains(char::is_control) {
            return Err(ServerError::InvalidCommand);
        }
        let suggestions = self.session(record.id).complete(text)?;
        Ok(tokio::time::timeout(COMPLETION_TIMEOUT, suggestions)
            .await
            .ok()
            .and_then(Result::ok)
            .unwrap_or_default())
    }

    pub async fn logs(&self, server: &str, query: LogQuery) -> Result<Logs, ServerError> {
        let record = self.find(server).await?;
        Ok(self.session(record.id).logs(query).await)
    }

    pub async fn detach(&self) {
        copied(&self.close()).await;
    }

    #[tracing::instrument(skip_all)]
    pub async fn shutdown(&self) {
        let sessions = self.close();
        for session in &sessions {
            session.suspend();
        }
        copied(&sessions).await;
        let settled = async {
            for session in &sessions {
                session.settled().await;
            }
        };
        if tokio::time::timeout(SHUTDOWN_GRACE, settled).await.is_ok() {
            return;
        }
        tracing::warn!(grace = ?SHUTDOWN_GRACE, "servers did not stop in time, killing them");
        for session in &sessions {
            let _ = session.kill();
        }
        for session in &sessions {
            session.settled().await;
        }
    }

    pub(super) async fn launch(self: &Arc<Self>, id: Uuid) -> Result<(), ServerError> {
        let (session, requests) = self.claim(id, Session::begin)?;
        if let Err(error) = self.db.servers().set_should_run(&id, true).await {
            session.finish(ServerStatus::Stopped, error.to_string());
            return Err(error.into());
        }
        self.spawn(id, session, requests, None);
        Ok(())
    }

    async fn settle(&self, id: Uuid) {
        if let Err(error) = self.db.servers().set_should_run(&id, false).await {
            tracing::error!(%id, %error, "failed to record that the server should stay stopped");
        }
    }

    pub(super) fn spawn_install(
        self: &Arc<Self>,
        id: Uuid,
        session: Arc<Session>,
        mut requests: Requests,
        pack: Option<PackInstall>,
    ) {
        let manager = self.clone();
        tokio::spawn(async move {
            let work = async {
                if let Some(pack) = pack {
                    manager.apply_pack(id, &session, pack).await?;
                }
                manager.prepare(id, &session).await
            };
            let outcome = tokio::select! {
                launch = work => match launch {
                    Ok(_) | Err(ServerError::PortInUse(_)) => Ok(INSTALLED),
                    Err(error) => Err(error),
                },
                () = cancelled(&mut requests) => Ok(INSTALL_CANCELLED),
            };
            conclude(&session, outcome.as_ref().copied());
        });
    }

    fn spawn(
        self: &Arc<Self>,
        id: Uuid,
        session: Arc<Session>,
        requests: Requests,
        link: Option<Link>,
    ) {
        let manager = self.clone();
        tokio::spawn(async move { manager.run(id, &session, requests, link).await });
    }

    #[tracing::instrument(skip_all, fields(%id))]
    async fn run(
        &self,
        id: Uuid,
        session: &Session,
        mut requests: Requests,
        mut link: Option<Link>,
    ) {
        let outcome = loop {
            let started = Instant::now();
            let outcome = self.attempt(id, session, &mut requests, link.take()).await;
            session.exited();
            while requests.try_recv().is_ok() {}
            let Err(error) = &outcome else {
                if session.restarting() {
                    continue;
                }
                break outcome;
            };
            if !error.is_crash()
                || started.elapsed() < STABLE_RUN
                || !self.restarts(id).await
                || !session.recover(format!(
                    "{error}, restarting in {} seconds",
                    RESTART_DELAY.as_secs()
                ))
            {
                break outcome;
            }
            tracing::warn!(%error, "server crashed, restarting it");
            tokio::select! {
                () = tokio::time::sleep(RESTART_DELAY) => {}
                () = cancelled(&mut requests) => {
                    if session.restarting() {
                        continue;
                    }
                    break Ok(());
                }
            }
        };
        if !session.suspended() {
            self.settle(id).await;
        }
        conclude(session, outcome.as_ref().map(|()| STOPPED));
    }

    async fn restarts(&self, id: Uuid) -> bool {
        match self.record(id).await {
            Ok(record) => record.restart_on_crash,
            Err(error) => {
                tracing::warn!(%error, "cannot read the crash setting");
                true
            }
        }
    }

    async fn attempt(
        &self,
        id: Uuid,
        session: &Session,
        requests: &mut Requests,
        link: Option<Link>,
    ) -> Result<(), ServerError> {
        let previous = match link {
            Some(link) => Some(link),
            None => self.previous(id, session).await?,
        };
        let link = match previous {
            Some(link) => {
                session.replay();
                link
            }
            None => tokio::select! {
                launch = self.prepare(id, session) => {
                    let shims = &self.shims;
                    let request = self.profile(&self.record(id).await?)?.commands.request;
                    shims
                        .launch(id, launch?, request)
                        .await
                        .map_err(ServerError::io(&shims.program))?
                }
                () = cancelled(requests) => return Ok(()),
            },
        };
        session.launched(link.stop.clone(), link.process.clone());
        tokio::select! {
            outcome = self.follow(id, link, session, requests) => outcome,
            never = self.watch_player_lists(id) => match never {},
        }
    }

    async fn prepare(&self, id: Uuid, session: &Session) -> Result<Launch, ServerError> {
        let record = self.record(id).await?;
        let version = record.software_version.as_deref();
        session.note(format!(
            "Preparing {} for Minecraft {}",
            version.map_or_else(
                || record.software.clone(),
                |version| format!("{} {version}", record.software)
            ),
            record.game_version
        ));
        let provider = self.providers.get(&record.software)?;
        let dir = self.dir(id);
        self.adopt_icon(&record).await;
        self.arrange_worlds(&dir, provider.profile().worlds, |text| session.note(text))
            .await?;
        provider
            .prepare(&Setup {
                dir: &dir,
                game_version: &record.game_version,
                software_version: version,
                ports: &record.ports,
                memory_max: record.memory_max,
                jvm_args: &record.jvm_args,
                java: record.java,
                note: &|text| session.note(text),
                on_stage: &|stage| session.stage(stage),
            })
            .await
    }

    async fn previous(&self, id: Uuid, session: &Session) -> Result<Option<Link>, ServerError> {
        let shims = &self.shims;
        let deadline = Instant::now() + SHUTDOWN_GRACE;
        let mut waiting = false;
        loop {
            match shims.previous(id).await {
                Previous::None => return Ok(None),
                Previous::Running(link) => return Ok(Some(link)),
                Previous::Ended { .. } => {
                    session.note(ENDED_UNSEEN);
                    shims.forget(id).await;
                    return Ok(None);
                }
                Previous::Unreachable(error)
                    if Instant::now() >= deadline || session.status() == ServerStatus::Stopping =>
                {
                    return Err(ServerError::ShimLost(error));
                }
                Previous::Unreachable(error) => {
                    tracing::warn!(%id, %error, "the previous run is alive but out of reach");
                    if !waiting {
                        waiting = true;
                        session.note(STILL_RUNNING);
                    }
                    tokio::time::sleep(RECOVERY_POLL).await;
                }
            }
        }
    }

    async fn follow(
        &self,
        id: Uuid,
        mut link: Link,
        session: &Session,
        requests: &mut Requests,
    ) -> Result<(), ServerError> {
        let layout = self.profile(&self.record(id).await?)?.logs;
        let reader = LogReader::new(&layout);
        let started = link
            .process
            .as_ref()
            .map_or_else(Utc::now, |process| process.started_at);
        let code = loop {
            tokio::select! {
                event = link.next() => match event.map_err(ServerError::ShimLost)? {
                    Event::Attached => {}
                    Event::Ready => session.ready(),
                    Event::Players(online) => session.follow_players(online),
                    Event::Output { at, text } => {
                        let mark = reader.mark(&text);
                        session.output(at, text, mark);
                    }
                    Event::Input { at, text } => session.replayed(at, text),
                    Event::Suggestions { id, start, values } => {
                        session.suggest(id, Suggestions { start, values });
                    }
                    Event::Ran { at, outcome } => session.ran(at, outcome),
                    Event::Exited(code) => break code,
                },
                Some(request) = requests.recv() => {
                    link.send(&request).await.map_err(ServerError::ShimLost)?;
                }
            }
        };
        self.shims.forget(id).await;
        tracing::info!(?code, "server process exited");
        match session.status() {
            ServerStatus::Stopping => Ok(()),
            ServerStatus::Running if code == Some(0) => Ok(()),
            _ => Err(ServerError::Crashed {
                code,
                report: self.crash_report(id, started).await,
            }),
        }
    }
}

async fn copied(sessions: &[Arc<Session>]) {
    let copied = async {
        for session in sessions {
            session.copied().await;
        }
    };
    if tokio::time::timeout(COPY_GRACE, copied).await.is_err() {
        tracing::warn!("a backup did not end in time");
    }
}

pub(super) fn conclude(session: &Session, outcome: Result<&str, &ServerError>) {
    match outcome {
        Ok(note) => {
            tracing::info!(note, "server operation finished");
            session.finish(ServerStatus::Stopped, note.to_owned());
        }
        Err(error) => {
            tracing::warn!(%error, "server operation failed");
            session.finish(
                ServerStatus::Failed {
                    error: ErrorPayload::of(error),
                },
                error.to_string(),
            );
        }
    }
}

pub(super) async fn detached<T: Send + 'static>(
    work: impl Future<Output = Result<T, ServerError>> + Send + 'static,
) -> Result<T, ServerError> {
    tokio::spawn(work)
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
}

pub(super) async fn cancelled(requests: &mut Requests) {
    if requests.recv().await.is_none() {
        std::future::pending::<()>().await;
    }
}
