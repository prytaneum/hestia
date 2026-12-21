use std::io;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use super::systemd;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub enum Launch {
    Service,
    Process(Child),
}

pub fn launch(binary: &Path) -> io::Result<Launch> {
    if systemd::manages(binary) && systemd::user_unit("start") {
        return Ok(Launch::Service);
    }
    spawn(binary).map(Launch::Process)
}

fn spawn(binary: &Path) -> io::Result<Child> {
    let mut command = Command::new(binary);
    command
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
