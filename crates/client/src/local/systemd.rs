use std::path::Path;
use std::process::{Command, Stdio};

const PACKAGED_BINARY: &str = "/usr/bin/hestiad";
const USER_UNIT: &str = "hestiad.service";

pub fn manages(binary: &Path) -> bool {
    cfg!(target_os = "linux") && binary == Path::new(PACKAGED_BINARY)
}

pub fn user_unit(action: &str) -> bool {
    Command::new("systemctl")
        .args(["--user", action, USER_UNIT])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
