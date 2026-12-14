use chrono::{DateTime, Utc};
use common::http::{self, RequestBuilder};
use reqwest::header::{DATE, HeaderMap};
use serde::de::DeserializeOwned;

use crate::auth::error::{AuthError, Step};

pub struct Dated<T> {
    pub date: DateTime<Utc>,
    pub value: T,
}

pub struct Reply<T> {
    pub date: DateTime<Utc>,
    pub headers: HeaderMap,
    pub body: T,
}

#[tracing::instrument(level = "debug", skip_all, fields(%step))]
pub async fn send<T: DeserializeOwned>(
    step: Step,
    request: RequestBuilder,
) -> Result<Reply<T>, AuthError> {
    let network = |source| AuthError::Network { step, source };

    let response = http::send_with_retry(request).await.map_err(network)?;
    let status = response.status();
    let headers = response.headers().clone();
    let date = server_date(&headers);
    let text = response.text().await.map_err(network)?;

    tracing::debug!(status = status.as_u16(), "response received");

    if !status.is_success() {
        return Err(AuthError::from_response(step, status.as_u16(), text));
    }

    let body = serde_json::from_str(&text).map_err(|_| AuthError::Service {
        step,
        status: status.as_u16(),
        body: text,
    })?;

    Ok(Reply {
        date,
        headers,
        body,
    })
}

fn server_date(headers: &HeaderMap) -> DateTime<Utc> {
    headers
        .get(DATE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| DateTime::parse_from_rfc2822(value).ok())
        .map_or_else(Utc::now, |date| date.with_timezone(&Utc))
}
