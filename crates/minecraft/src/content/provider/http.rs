use common::http::{RequestBuilder, send_with_retry};
use serde::de::DeserializeOwned;

use crate::content::ContentError;

pub(super) async fn json<T: DeserializeOwned>(
    provider: &str,
    request: RequestBuilder,
) -> Result<T, ContentError> {
    let response = send_with_retry(request)
        .await
        .map_err(ContentError::Network)?;
    let status = response.status().as_u16();
    if !response.status().is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(ContentError::Service {
            provider: provider.to_owned(),
            status,
            body,
        });
    }
    let bytes = response.bytes().await.map_err(ContentError::Network)?;
    serde_json::from_slice(&bytes).map_err(|source| ContentError::InvalidResponse {
        provider: provider.to_owned(),
        source,
    })
}
