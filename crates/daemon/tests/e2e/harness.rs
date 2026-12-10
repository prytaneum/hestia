use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::Duration;

use client::proto::entry::{ProcessSpec, ProcessState};
use client::Client;

/// A spawned daemon that is stopped and reaped on drop.
pub(crate) struct Daemon {
    child: Child,
    pub(crate) home: PathBuf,
    /// Held when this daemon owns its data home, so the directory outlives the
    /// process and is removed with it. A test driving two daemons over one home
    /// keeps the guard itself instead.
    _home: Option<tempfile::TempDir>,
}

impl Daemon {
    pub(crate) fn wait_exit(&mut self) {
        for _ in 0..100 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("daemon did not exit within 5s");
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(crate) fn temp_home() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("hestia-e2e-")
        .tempdir()
        .expect("temp dir")
}

pub(crate) async fn spawn_daemon() -> (Daemon, Client) {
    let home = temp_home();
    spawn_daemon_at(home.path().to_path_buf(), Some(home)).await
}

pub(crate) async fn spawn_daemon_at(
    home: PathBuf,
    guard: Option<tempfile::TempDir>,
) -> (Daemon, Client) {
    let sock = endpoint(&home);
    let child = Command::new(env!("CARGO_BIN_EXE_hestiad"))
        .arg("serve")
        .env("HESTIA_SOCK", &sock)
        .env("HESTIA_HOME", &home)
        .env("HESTIA_NO_TRAY", "1")
        .env("HESTIA_LOG", "info")
        .spawn()
        .expect("spawn hestiad");

    let mut client = None;
    for _ in 0..100 {
        if let Ok(c) = Client::connect_to(&sock).await {
            if c.app().ping().await.is_ok() {
                client = Some(c);
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let client = client.expect("daemon did not become reachable within 5s");
    (
        Daemon {
            child,
            home,
            _home: guard,
        },
        client,
    )
}

#[cfg(unix)]
pub(crate) fn endpoint(home: &Path) -> PathBuf {
    home.join("hestiad.sock")
}

#[cfg(windows)]
pub(crate) fn endpoint(home: &Path) -> PathBuf {
    let name = home.file_name().expect("a temp dir name").to_string_lossy();
    PathBuf::from(format!(r"\\.\pipe\{name}"))
}

pub(crate) fn shell(posix: &str, cmd: &str) -> ProcessSpec {
    #[cfg(unix)]
    let (program, args) = ("/bin/sh".to_owned(), ["-c", posix]);
    #[cfg(windows)]
    let (program, args) = (
        format!(r"{}\System32\cmd.exe", std::env::var("SystemRoot").unwrap()),
        ["/d", "/c", cmd],
    );
    let _ = (posix, cmd);
    ProcessSpec {
        program,
        args: args.iter().map(|arg| arg.to_string()).collect(),
        ..Default::default()
    }
}

pub(crate) fn repeating(line: &str) -> ProcessSpec {
    shell(
        &format!("while true; do echo {line}; sleep 1; done"),
        &format!("for /l %i in (0,0,1) do @(echo {line}& ping -n 2 127.0.0.1 >nul)"),
    )
}

pub(crate) async fn eventually(what: &str, mut reached: impl AsyncFnMut() -> bool) {
    let polled = async {
        while !reached().await {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), polled)
        .await
        .expect(what);
}

pub(crate) async fn next_event(events: &mut client::Listener) -> client::Event {
    tokio::time::timeout(Duration::from_secs(10), events.recv())
        .await
        .expect("an event within the timeout")
        .expect("the stream is open")
}

pub(crate) async fn state_of(client: &Client, process: &str) -> ProcessState {
    client
        .process()
        .status(process)
        .await
        .expect("process.status")
        .state
}
