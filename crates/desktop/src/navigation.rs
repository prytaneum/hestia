//! The shell's own wall around a `Frame` page's navigations, which does not depend on the CSP.
//!
//! The main window's `frame-src` should hold a sandboxed page to the plugin scheme, but a dev build
//! on WebKitGTK showed a page navigating itself to `hestia-image:` and to a loopback URL with no
//! violation at all. Every navigation the main webview decides, in any of its frames (WebKitGTK's
//! policy decision covers subframes, and wry hands the handler only the URL), is therefore allowed
//! only to the app's own origin, the plugin scheme and `about:blank`.
//!
//! The sign-in window is another webview and goes to Microsoft; it is not held to this.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Runtime, Url};

use crate::frame;

const MAIN: &str = "main";
const DEV_PORT: u16 = 1420;

pub(crate) fn allows(url: &Url, dev: bool) -> bool {
    let plugin_host = format!("{}.localhost", frame::SCHEME);
    match (url.scheme(), url.host_str()) {
        ("about", _) => url.as_str() == "about:blank",
        ("tauri", Some("localhost")) => true,
        ("http" | "https", Some("tauri.localhost")) => true,
        ("http", Some("localhost")) => dev && url.port() == Some(DEV_PORT),
        (scheme, Some("localhost")) => scheme == frame::SCHEME,
        ("http", Some(host)) => host == plugin_host,
        _ => false,
    }
}

pub fn guard<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("navigation")
        .on_navigation(|webview, url| {
            if webview.label() != MAIN || allows(url, cfg!(dev)) {
                return true;
            }
            tracing::debug!(scheme = url.scheme(), host = ?url.host_str(), "navigation refused");
            #[cfg(feature = "isolation")]
            crate::probe::count_refused_navigation();
            false
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_may_go_only_to_the_app_the_plugin_scheme_and_a_blank_page() {
        let dev_url = serde_json::from_str::<serde_json::Value>(include_str!("../tauri.conf.json"))
            .unwrap()["build"]["devUrl"]
            .as_str()
            .unwrap()
            .to_owned();
        for (url, dev, allowed) in [
            ("tauri://localhost/index.html", false, true),
            ("http://tauri.localhost/plugins/a/b", false, true),
            ("https://tauri.localhost/", false, true),
            ("hestia-plugin://localhost/tour/ab/frame.html", false, true),
            (
                "hestia-plugin://localhost/tour/ab/assets/a.html",
                true,
                true,
            ),
            (
                "http://hestia-plugin.localhost/tour/ab/frame.html",
                false,
                true,
            ),
            ("about:blank", false, true),
            (dev_url.as_str(), true, true),
            (dev_url.as_str(), false, false),
            ("http://localhost:3000/", true, false),
            ("http://localhost/", true, false),
            ("hestia-image://localhost/fetch?u=x&t=y", false, false),
            ("http://hestia-image.localhost/fetch?u=x", false, false),
            ("http://127.0.0.1:8080/hit", true, false),
            ("https://example.com/", false, false),
            ("https://tauri.localhost.example.com/", false, false),
            ("about:srcdoc", false, false),
            ("data:text/html,x", false, false),
            ("blob:hestia-plugin://localhost/x", false, false),
            ("asset://localhost/x.png", false, false),
            ("file:///etc/passwd", false, false),
            ("javascript:alert(1)", false, false),
        ] {
            let parsed = Url::parse(url).unwrap();
            assert_eq!(allows(&parsed, dev), allowed, "{url} dev={dev}");
        }
    }
}
