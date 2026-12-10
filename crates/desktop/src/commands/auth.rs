//! Microsoft sign-in is a shell command because only the shell can read the cross-origin
//! sign-in window's URL to catch the `?code=` redirect.

use std::time::{Duration, Instant};

use client::proto::accounts::{Account, LoginMethod};
use tauri::{AppHandle, Manager, UserAttentionType, WebviewUrl, WebviewWindowBuilder};

use crate::bridge::{acquire, CallError};

/// Where the sisu flow redirects with the OAuth code; the engine's `REPLY_URL`.
const REDIRECT_PREFIX: &str = "https://login.live.com/oauth20_desktop.srf";
const SIGNIN_LABEL: &str = "signin";
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const FLOW_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// `None` when the user closes the sign-in window: a cancel, not an error.
#[tauri::command]
pub async fn account_login_sisu(app: AppHandle) -> Result<Option<Account>, CallError> {
    let client = acquire(&app).await?;
    tracing::info!("sisu sign-in started");
    let begin = client.accounts().begin_login(LoginMethod::Sisu).await?;
    if begin.url.is_empty() {
        return Err(CallError::other("daemon returned no sign-in URL"));
    }

    if let Some(existing) = app.get_webview_window(SIGNIN_LABEL) {
        let _ = existing.close();
    }
    let url = begin
        .url
        .parse()
        .map_err(|_| CallError::other("could not parse the sign-in URL"))?;
    let window = WebviewWindowBuilder::new(&app, SIGNIN_LABEL, WebviewUrl::External(url))
        .title("Sign in to Microsoft")
        .inner_size(520.0, 720.0)
        .decorations(false)
        .focused(true)
        .center()
        .build()
        .map_err(|e| CallError::other(format!("could not open the sign-in window: {e}")))?;
    let _ = window.set_focus();
    let _ = window.request_user_attention(Some(UserAttentionType::Critical));

    let started = Instant::now();
    loop {
        if started.elapsed() >= FLOW_TIMEOUT {
            tracing::warn!("sisu sign-in timed out");
            let _ = window.close();
            return Err(CallError::other("sign-in timed out"));
        }
        if window.title().is_err() {
            tracing::info!("sisu sign-in cancelled");
            return Ok(None);
        }
        if let Ok(current) = window.url() {
            if current.as_str().starts_with(REDIRECT_PREFIX) {
                if let Some(code) = current
                    .query_pairs()
                    .find(|(key, _)| key == "code")
                    .map(|(_, value)| value.into_owned())
                {
                    let _ = window.close();
                    let account = client.accounts().complete_login(&begin.id, &code).await?;
                    tracing::info!(name = %account.name, "sisu sign-in complete");
                    return Ok(Some(account));
                }
            }
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}
