//! A `.hestia` archive the app is opened with, at launch or through single-instance. The
//! webview takes a pending one at boot and listens for the event afterwards.

use std::sync::Mutex;

use tauri::{Emitter, Manager, State};

/// The webview event for a file opened while the app was running.
const ARCHIVE_OPENED: &str = "archive-opened";

/// A path given before the webview could listen. Taken exactly once.
#[derive(Default)]
pub struct PendingArchive(Mutex<Option<String>>);

impl PendingArchive {
    pub fn set(&self, path: String) {
        *self.0.lock().unwrap() = Some(path);
    }

    fn take(&self) -> Option<String> {
        self.0.lock().unwrap().take()
    }
}

/// The first argument that is an existing file; flags and moved paths are ignored.
pub fn archive_from(argv: &[String]) -> Option<String> {
    argv.iter()
        .skip(1)
        .find(|arg| !arg.starts_with('-') && std::path::Path::new(arg).is_file())
        .cloned()
}

pub fn deliver(app: &tauri::AppHandle, path: String) {
    tracing::info!(path, "an archive was opened with the app");
    if let Err(e) = app.emit(ARCHIVE_OPENED, &path) {
        tracing::warn!(error = %e, "cannot deliver the opened archive; holding it");
        app.state::<PendingArchive>().set(path);
    }
}

#[tauri::command]
pub fn pending_archive(pending: State<'_, PendingArchive>) -> Option<String> {
    pending.take()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn the_executable_and_flags_are_not_the_file() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let path = file.path().to_string_lossy().into_owned();

        assert_eq!(
            archive_from(&argv(&["hestia-desktop", "--quit", &path])),
            Some(path.clone())
        );
        assert_eq!(archive_from(&argv(&["hestia-desktop"])), None);
        assert_eq!(archive_from(&argv(&["hestia-desktop", "--quit"])), None);
        assert_eq!(
            archive_from(&argv(&["hestia-desktop", "/nowhere/gone.hestia"])),
            None,
            "a path that no longer exists is not worth an error"
        );
        assert_eq!(
            archive_from(&argv(&[&path])),
            None,
            "the first argument is the executable"
        );
    }
}
