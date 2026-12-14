use std::io;
use std::process::{ExitStatus, Stdio};

use tokio::io::AsyncRead;
use tokio::process::{Child, Command};

use super::{BoxFuture, GameChild, Runner};
use crate::instance::InstanceError;
use crate::instance::launch::{Credentials, LaunchSpec, Session};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, Default)]
pub struct Direct;

impl Runner for Direct {
    fn session(&self, credentials: Credentials) -> Session {
        Session::new(credentials)
    }

    fn spawn(
        &self,
        spec: LaunchSpec,
        session: Session,
    ) -> Result<Box<dyn GameChild>, InstanceError> {
        let mut command = Command::new(&spec.java);
        command
            .args(
                spec.jvm_args
                    .iter()
                    .map(|argument| session.render(argument)),
            )
            .arg(&spec.main_class)
            .args(
                spec.game_args
                    .iter()
                    .map(|argument| session.render(argument)),
            )
            .current_dir(&spec.game_dir)
            .envs(spec.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);

        let child = command.spawn().map_err(InstanceError::io(&spec.java))?;
        tracing::info!(pid = ?child.id(), "game process spawned");
        Ok(Box::new(DirectChild {
            child,
            _session: session,
        }))
    }
}

struct DirectChild {
    child: Child,
    _session: Session,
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
