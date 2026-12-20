use minecraft::instance::{InstanceError, Instances};
use percent_encoding::percent_decode_str;
use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager, UriSchemeResponder};
use uuid::Uuid;

pub const SCHEME: &str = "screenshot";

const THUMBNAIL: &str = "thumbnail";
const CACHE_CONTROL: &str = "private, max-age=31536000, immutable";

pub fn serve(app: &AppHandle, request: Request<Vec<u8>>, responder: UriSchemeResponder) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        responder.respond(respond(&app, &request).await);
    });
}

async fn respond(app: &AppHandle, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let Some((id, file_name)) = target(request.uri().path()) else {
        return status(StatusCode::BAD_REQUEST);
    };
    let Some(instances) = app.try_state::<Instances>() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let result = if request
        .uri()
        .query()
        .is_some_and(|query| query.split('&').any(|part| part == THUMBNAIL))
    {
        instances.screenshot_thumbnail(id, &file_name).await
    } else {
        instances.screenshot_bytes(id, &file_name).await
    };
    match result {
        Ok(bytes) => Response::builder()
            .header(header::CONTENT_TYPE, mime(&bytes))
            .header(header::CACHE_CONTROL, CACHE_CONTROL)
            .body(bytes)
            .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR)),
        Err(InstanceError::ScreenshotNotFound(_)) => status(StatusCode::NOT_FOUND),
        Err(error) => {
            tracing::warn!(%id, file_name, %error, "failed to serve screenshot");
            status(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

fn target(path: &str) -> Option<(Uuid, String)> {
    let decoded = percent_decode_str(path.trim_start_matches('/'))
        .decode_utf8()
        .ok()?;
    let (id, file_name) = decoded.split_once('/')?;
    Some((id.parse().ok()?, file_name.to_owned()))
}

fn mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\xff\xd8\xff") {
        "image/jpeg"
    } else {
        "image/png"
    }
}

fn status(code: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = code;
    response
}
