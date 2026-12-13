use std::time::Duration;

use reqwest::{RequestBuilder, Response};

const RETRIES: usize = 3;
const RETRY_DELAY: Duration = Duration::from_millis(250);

pub async fn send_with_retry(request: RequestBuilder) -> Result<Response, reqwest::Error> {
    let mut attempt = 0;
    loop {
        let Some(next) = request.try_clone() else {
            return request.send().await;
        };
        match next.send().await {
            Err(error) if (error.is_connect() || error.is_timeout()) && attempt < RETRIES => {
                attempt += 1;
                tracing::warn!(attempt, max = RETRIES, %error, "request failed, retrying");
                tokio::time::sleep(RETRY_DELAY).await;
            }
            result => return result,
        }
    }
}
