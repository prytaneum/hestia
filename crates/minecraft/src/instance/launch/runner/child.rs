use std::future::Future;
use std::io;
use std::pin::Pin;
use std::process::ExitStatus;

use tokio::io::AsyncRead;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait GameChild: Send {
    fn pid(&self) -> Option<u32>;

    fn take_stdout(&mut self) -> Option<Box<dyn AsyncRead + Send + Unpin>>;

    fn take_stderr(&mut self) -> Option<Box<dyn AsyncRead + Send + Unpin>>;

    fn kill(&mut self) -> BoxFuture<'_, io::Result<()>>;

    fn wait(&mut self) -> BoxFuture<'_, io::Result<ExitStatus>>;
}
