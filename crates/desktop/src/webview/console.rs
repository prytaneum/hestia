use tauri::{AppHandle, Manager};

#[cfg(all(dev, target_os = "linux"))]
pub fn pipe_to_terminal(app: &AppHandle) {
    use webkit2gtk::{SettingsExt, WebViewExt};

    for (label, window) in app.webview_windows() {
        let applied = window.with_webview(|webview| {
            if let Some(settings) = webview.inner().settings() {
                settings.set_enable_write_console_messages_to_stdout(true);
            }
        });
        if let Err(error) = applied {
            tracing::warn!(%error, label, "cannot pipe the webview console");
        }
    }
}

#[cfg(not(all(dev, target_os = "linux")))]
pub fn pipe_to_terminal(_: &AppHandle) {}
