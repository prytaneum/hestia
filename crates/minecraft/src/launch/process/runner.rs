use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::{ExitStatus, Stdio};

use tokio::io::AsyncRead;
use tokio::process::{Child, Command};

use super::Secrets;

#[derive(Debug, Clone)]
pub struct LaunchSpec {
    pub java: PathBuf,
    pub java_home: Option<PathBuf>,
    pub main_class: String,
    pub game_dir: PathBuf,
    pub memory_max: u32,
    pub jvm_args: Vec<String>,
    pub game_args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub read_only: Vec<PathBuf>,
    pub read_write: Vec<PathBuf>,
}

pub trait Runner: Send + Sync {
    fn spawn(&self, spec: LaunchSpec, secrets: &Secrets) -> io::Result<Box<dyn GameChild>>;
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait GameChild: Send {
    fn pid(&self) -> Option<u32>;

    fn take_stdout(&mut self) -> Option<Box<dyn AsyncRead + Send + Unpin>>;

    fn take_stderr(&mut self) -> Option<Box<dyn AsyncRead + Send + Unpin>>;

    fn kill(&mut self) -> BoxFuture<'_, io::Result<()>>;

    fn wait(&mut self) -> BoxFuture<'_, io::Result<ExitStatus>>;
}

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, Default)]
pub struct Direct;

impl Runner for Direct {
    fn spawn(&self, spec: LaunchSpec, secrets: &Secrets) -> io::Result<Box<dyn GameChild>> {
        let mut command = Command::new(&spec.java);
        command
            .args(
                spec.jvm_args
                    .iter()
                    .map(|argument| secrets.render(argument)),
            )
            .arg(&spec.main_class)
            .args(
                spec.game_args
                    .iter()
                    .map(|argument| secrets.render(argument)),
            )
            .current_dir(&spec.game_dir)
            .envs(spec.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);

        let child = command.spawn()?;
        tracing::info!(pid = ?child.id(), main_class = %spec.main_class, "java process spawned");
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
