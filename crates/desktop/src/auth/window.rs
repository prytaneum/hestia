use std::time::Duration;

use common::error::ErrorPayload;
use minecraft::auth::{AuthError, REDIRECT_URL};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tokio::sync::mpsc;

use crate::command::CommandResult;

const LABEL: &str = "signin";
const TIMEOUT: Duration = Duration::from_mins(10);

enum Event {
    Redirected(Option<String>),
    Closed,
}

pub async fn sign_in(app: &AppHandle, url: &str) -> CommandResult<String> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.close().map_err(ErrorPayload::internal)?;
    }

    let url = Url::parse(url).map_err(ErrorPayload::internal)?;
    let (tx, mut rx) = mpsc::unbounded_channel();

    let on_navigation = {
        let tx = tx.clone();
        move |url: &Url| match redirect_code(url) {
            Some(code) => {
                let _ = tx.send(Event::Redirected(code));
                false
            }
            None => true,
        }
    };

    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(url))
        .title("Sign in with Microsoft")
        .inner_size(500.0, 650.0)
        .min_inner_size(400.0, 500.0)
        .center()
        .focused(true)
        .on_navigation(on_navigation)
        .build()
        .map_err(ErrorPayload::internal)?;

    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let _ = tx.send(Event::Closed);
        }
    });

    tracing::debug!("sign-in window opened");
    let result = tokio::time::timeout(TIMEOUT, rx.recv()).await;
    let _ = window.close();

    match result {
        Ok(Some(Event::Redirected(Some(code)))) => Ok(code),
        Ok(Some(Event::Redirected(None) | Event::Closed) | None) => {
            Err(AuthError::Cancelled.into())
        }
        Err(_) => Err(AuthError::TimedOut.into()),
    }
}

fn redirect_code(url: &Url) -> Option<Option<String>> {
    url.as_str().starts_with(REDIRECT_URL).then(|| {
        url.query_pairs()
            .find(|(key, _)| key == "code")
            .map(|(_, code)| code.into_owned())
    })
}
