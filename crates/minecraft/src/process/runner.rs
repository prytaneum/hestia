use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::{ExitStatus, Stdio};

#[cfg(windows)]
use common::process::CREATE_NO_WINDOW;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::process::{Child, Command};

use super::Secrets;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Entry {
    Class(String),
    Jar(PathBuf),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchSpec {
    pub java: PathBuf,
    pub java_home: Option<PathBuf>,
    pub entry: Entry,
    pub game_dir: PathBuf,
    pub memory_max: u32,
    pub jvm_args: Vec<String>,
    pub game_args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub read_only: Vec<PathBuf>,
    pub read_write: Vec<PathBuf>,
    pub console: bool,
}

pub trait Runner: Send + Sync {
    fn spawn(&self, spec: LaunchSpec, secrets: &Secrets) -> io::Result<Box<dyn GameChild>>;
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait GameChild: Send {
    fn pid(&self) -> Option<u32>;

    fn take_stdin(&mut self) -> Option<Box<dyn AsyncWrite + Send + Unpin>>;

    fn take_stdout(&mut self) -> Option<Box<dyn AsyncRead + Send + Unpin>>;

    fn take_stderr(&mut self) -> Option<Box<dyn AsyncRead + Send + Unpin>>;

    fn kill(&mut self) -> BoxFuture<'_, io::Result<()>>;

    fn wait(&mut self) -> BoxFuture<'_, io::Result<ExitStatus>>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Direct;

impl Runner for Direct {
    fn spawn(&self, spec: LaunchSpec, secrets: &Secrets) -> io::Result<Box<dyn GameChild>> {
        let mut command = Command::new(&spec.java);
        command.args(
            spec.jvm_args
                .iter()
                .map(|argument| secrets.render(argument)),
        );
        match &spec.entry {
            Entry::Class(class) => command.arg(class),
            Entry::Jar(jar) => command.arg("-jar").arg(jar),
        };
        command
            .args(
                spec.game_args
                    .iter()
                    .map(|argument| secrets.render(argument)),
            )
            .current_dir(&spec.game_dir)
            .envs(spec.env.iter().map(|(key, value)| (key, value)))
            .stdin(if spec.console {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);
        #[cfg(unix)]
        if spec.console {
            command.process_group(0);
        }

        let child = command.spawn()?;
        tracing::info!(pid = ?child.id(), entry = ?spec.entry, "java process spawned");
        Ok(Box::new(DirectChild { child }))
    }
}

struct DirectChild {
    child: Child,
}

impl GameChild for DirectChild {
    fn pid(&self) -> Option<u32> {
        self.child.id()
    }

    fn take_stdin(&mut self) -> Option<Box<dyn AsyncWrite + Send + Unpin>> {
        self.child
            .stdin
            .take()
            .map(|stdin| Box::new(stdin) as Box<dyn AsyncWrite + Send + Unpin>)
    }

    fn take_stdout(&mut self) -> Option<Box<dyn AsyncRead + Send + Unpin>> {
        self.child
            .stdout
            .take()
            .map(|stdout| Box::new(stdout) as Box<dyn AsyncRead + Send + Unpin>)
    }

    fn take_stderr(&mut self) -> Option<Box<dyn AsyncRead + Send + Unpin>> {
        self.child
            .stderr
            .take()
            .map(|stderr| Box::new(stderr) as Box<dyn AsyncRead + Send + Unpin>)
    }

    fn kill(&mut self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(self.child.kill())
    }

    fn wait(&mut self) -> BoxFuture<'_, io::Result<ExitStatus>> {
        Box::pin(self.child.wait())
    }
}
