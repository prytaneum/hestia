use std::io;
use std::path::Path;
use std::process::{Child, Command, Stdio};

#[cfg(windows)]
use common::process::CREATE_NO_WINDOW;

use storage::HOME_ENV;

use super::systemd;

pub enum Launch {
    Service,
    Process(Child),
}

pub fn launch(binary: &Path, home: &Path) -> io::Result<Launch> {
    if systemd::manages(binary) && systemd::user_unit("start") {
        return Ok(Launch::Service);
    }
    spawn(binary, home).map(Launch::Process)
}

fn spawn(binary: &Path, home: &Path) -> io::Result<Child> {
    let mut command = Command::new(binary);
    command
        .env(HOME_ENV, home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command.spawn()
}
