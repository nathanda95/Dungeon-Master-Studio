use crate::{
    assets::{self, Media},
    contracts,
};
use sqlx::SqlitePool;
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
use tauri::{
    http::{header, Method, Request, Response, StatusCode},
    AppHandle, Manager, UriSchemeContext, UriSchemeResponder, Wry,
};

fn empty(status: StatusCode) -> Response<Vec<u8>> {
    Response::builder().status(status).body(Vec::new()).unwrap()
}

fn range(value: Option<&str>, length: u64) -> Option<(u64, u64)> {
    if length == 0 {
        return None;
    }
    let Some(value) = value else {
        return Some((0, length - 1));
    };
    let (from, to) = value.strip_prefix("bytes=")?.split_once('-')?;
    let (start, end) = if from.is_empty() {
        let suffix: u64 = to.parse().ok()?;
        (length.saturating_sub(suffix), length - 1)
    } else {
        let end = if to.is_empty() {
            length - 1
        } else {
            to.parse::<u64>().ok()?.min(length - 1)
        };
        (from.parse().ok()?, end)
    };
    (start <= end && end < length).then_some((start, end))
}

pub fn serve(
    context: UriSchemeContext<'_, Wry>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    if context.webview_label() != "gm" {
        responder.respond(empty(StatusCode::FORBIDDEN));
        return;
    }
    let app = context.app_handle().clone();
    tauri::async_runtime::spawn(async move {
        responder.respond(fetch(app, request).await);
    });
}

async fn fetch(app: AppHandle, request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    if !matches!(*request.method(), Method::GET | Method::HEAD) {
        return empty(StatusCode::METHOD_NOT_ALLOWED);
    }
    let id = request.uri().path().trim_start_matches('/');
    if contracts::id(id).is_err() {
        return empty(StatusCode::NOT_FOUND);
    }
    let Some(db) = app.try_state::<SqlitePool>() else {
        return empty(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Some(media) = app.try_state::<Media>() else {
        return empty(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Ok((path, mime)) = assets::asset_path(&db, &media, id).await else {
        return empty(StatusCode::NOT_FOUND);
    };
    if !matches!(mime.as_str(), "audio/mpeg" | "audio/wav" | "audio/ogg") {
        return empty(StatusCode::NOT_FOUND);
    }
    let request_range = request
        .headers()
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let head = request.method() == Method::HEAD;
    tauri::async_runtime::spawn_blocking(move || read(&path, &mime, request_range.as_deref(), head))
        .await
        .unwrap_or_else(|_| empty(StatusCode::INTERNAL_SERVER_ERROR))
}

fn read(path: &Path, mime: &str, request_range: Option<&str>, head: bool) -> Response<Vec<u8>> {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return empty(StatusCode::NOT_FOUND);
    };
    if !metadata.is_file() || metadata.len() > 32 * 1024 * 1024 {
        return empty(StatusCode::NOT_FOUND);
    }
    let length = metadata.len();
    let Some((start, end)) = range(request_range, length) else {
        return Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::CONTENT_RANGE, format!("bytes */{length}"))
            .body(Vec::new())
            .unwrap();
    };
    let count = end - start + 1;
    let mut buffer = Vec::new();
    if !head {
        let Ok(mut file) = fs::File::open(path) else {
            return empty(StatusCode::NOT_FOUND);
        };
        if file
            .seek(SeekFrom::Start(start))
            .and_then(|_| file.take(count).read_to_end(&mut buffer))
            .is_err()
            || buffer.len() as u64 != count
        {
            return empty(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
    let mut response = Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_LENGTH, count)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*");
    if request_range.is_some() {
        response = response.status(StatusCode::PARTIAL_CONTENT).header(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{length}"),
        );
    }
    response
        .body(buffer)
        .unwrap_or_else(|_| empty(StatusCode::INTERNAL_SERVER_ERROR))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streams_single_ranges() {
        assert_eq!(range(Some("bytes=2-5"), 15), Some((2, 5)));
        assert_eq!(range(Some("bytes=-3"), 15), Some((12, 14)));
        assert_eq!(range(Some("bytes=14-"), 15), Some((14, 14)));
        assert_eq!(range(Some("bytes=15-"), 15), None);
        assert_eq!(range(Some("bytes=0-5,10-12"), 15), None);
        let file = tempfile::NamedTempFile::new().unwrap();
        fs::write(file.path(), b"0123456789").unwrap();
        let body = read(file.path(), "audio/wav", Some("bytes=2-5"), false);
        assert_eq!(body.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(body.body(), b"2345");
    }
}
