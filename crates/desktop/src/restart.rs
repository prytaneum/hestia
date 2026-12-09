//! Restarting the main webview's web content: the one place that differs by platform.
//!
//! WebKitGTK runs a sandboxed iframe in the app's own web process, so a page that never yields
//! freezes the app, and a reload is a message that process has to answer. The web process is
//! terminated instead, and the page reloads when the view reports it gone. Elsewhere the webview
//! reloads through Tauri.

use tauri::{AppHandle, Manager, WebviewWindow};

#[cfg(target_os = "linux")]
pub fn arm(window: &WebviewWindow) {
    use webkit2gtk::WebViewExt;

    let armed = window.with_webview(|webview| {
        webview
            .inner()
            .connect_web_process_terminated(|view, reason| {
                tracing::warn!(?reason, "the web process ended; reloading the app");
                view.reload();
            });
    });
    if let Err(error) = armed {
        tracing::warn!(%error, "cannot reach the webview; a hung page will not be recovered");
    }
}

#[cfg(not(target_os = "linux"))]
pub fn arm(_: &WebviewWindow) {}

#[cfg(target_os = "linux")]
fn restart(window: &WebviewWindow) -> tauri::Result<()> {
    use webkit2gtk::WebViewExt;

    window.with_webview(|webview| webview.inner().terminate_web_process())
}

#[cfg(not(target_os = "linux"))]
fn restart(window: &WebviewWindow) -> tauri::Result<()> {
    window.reload()
}

pub fn web_content(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if let Err(error) = restart(&window) {
        tracing::error!(%error, "cannot restart the web content");
    }
}
