//! Launching and closing the desktop shell. Its single-instance handling absorbs a second
//! launch, so the tray does not track it.

use std::process::Command;

pub fn launch() {
    spawn(&[], "desktop launched", "cannot launch the desktop");
}

/// A no-op when no shell is running.
pub fn quit() {
    spawn(
        &[common::app::DESKTOP_QUIT_ARG],
        "desktop quit signalled",
        "cannot signal the desktop to quit",
    );
}

fn spawn(args: &[&str], ok_msg: &str, err_msg: &str) {
    // Inside an AppImage the shell runs only through the image's launcher,
    // which sets up the libraries and working directory its webview needs.
    let program = common::appimage::image()
        .or_else(|| common::paths::sibling_binary(common::app::DESKTOP_BIN));
    let Some(program) = program else {
        tracing::warn!("desktop binary not found in this layout");
        return;
    };

    let mut cmd = Command::new(&program);
    cmd.args(args);
    common::process::detach(&mut cmd);

    match cmd.spawn() {
        Ok(child) => tracing::info!(pid = child.id(), "{ok_msg}"),
        Err(e) => tracing::warn!("{err_msg}: {e}"),
    }
}
