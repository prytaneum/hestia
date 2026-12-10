use std::process::{Command, Stdio};

/// Plugin-supplied links reach this: https only, and no quotes to break out of a command line.
pub fn open_browser(url: &str) {
    if !url.starts_with("https://") || url.contains(['"', '\'']) {
        return;
    }
    let mut command = if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg(url);
        c
    } else if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    let _ = command.stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}
