//! The dashboard, embedded in the binary, and how it is sent: small, and only once to a browser
//! that holds it already.
//!
//! Compressed here with `flate2`, which `lofty` already brings, rather than by a layer over every
//! route: relayed music and uploads must not go through one. Each file is made smaller once, the
//! first time a browser takes it that way.

use crate::lock::LockExt;
use axum::{
    body::{Body, Bytes},
    http::{header, HeaderMap, HeaderValue, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use flate2::{write::GzEncoder, Compression};
use rust_embed::{EmbeddedFile, RustEmbed};
use std::collections::HashMap;
use std::io::Write;
use std::sync::{LazyLock, Mutex};

#[derive(RustEmbed)]
#[folder = "dashboard/dist/"]
pub struct DashboardAssets;

/// Vite names these after their content: another content is another name.
const NAMED_BY_CONTENT: &str = "assets/";
/// Folders of files, where a name that is not there is a mistake and not a screen of the dashboard.
const FILES: [&str; 4] = [NAMED_BY_CONTENT, "fonts/", "friends/", "planets/"];

/// The smaller form of each file that was asked for, by the hash of its content.
static SMALLER: LazyLock<Mutex<HashMap<[u8; 32], Bytes>>> = LazyLock::new(Mutex::default);

pub async fn static_dashboard_handler(uri: Uri, headers: HeaderMap) -> Response {
    let path = uri.path().trim_start_matches('/');
    if let Some(file) = DashboardAssets::get(path) {
        return send(path, file, &headers);
    }
    // A browser that still has the page from before an update asks for scripts that are gone.
    // Answering with a page would have it read HTML as a script.
    if FILES.iter().any(|folder| path.starts_with(folder)) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match DashboardAssets::get("index.html") {
        Some(page) => send("index.html", page, &headers),
        None => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, HeaderValue::from_static("text/html"))],
            "<h1>Agro Web Dashboard</h1><p>Frontend assets building...</p>",
        )
            .into_response(),
    }
}

fn send(path: &str, file: EmbeddedFile, asked: &HeaderMap) -> Response {
    let hash = file.metadata.sha256_hash();
    let tag = format!("\"{}\"", hex::encode(&hash[..12]));
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let shrinks = shrinks(mime.as_ref());

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(if path.starts_with(NAMED_BY_CONTENT) {
            "public, max-age=31536000, immutable"
        } else {
            // Kept, and asked about each time: an update shows at once.
            "no-cache"
        }),
    );
    if shrinks {
        headers.insert(header::VARY, HeaderValue::from_static("Accept-Encoding"));
    }
    let small = shrinks && takes_gzip(asked);
    // One content in two forms: the smaller one's name says "as good as".
    let named = if small {
        format!("W/{tag}")
    } else {
        tag.clone()
    };
    if let Ok(value) = HeaderValue::from_str(&named) {
        headers.insert(header::ETAG, value);
    }
    if holds(asked, &tag) {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }

    // A MIME type is ASCII by construction; the fallback exists only to keep the type total.
    let content_type = HeaderValue::from_str(mime.as_ref())
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    headers.insert(header::CONTENT_TYPE, content_type);
    if small {
        if let Some(body) = smaller(hash, &file.data) {
            headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
            return (headers, Body::from(body)).into_response();
        }
    }
    (headers, Body::from(file.data)).into_response()
}

/// What is worth making smaller on the way: pictures and fonts already are.
fn shrinks(mime: &str) -> bool {
    mime.starts_with("text/")
        || mime.contains("javascript")
        || mime.contains("json")
        || mime == "image/svg+xml"
}

/// Does the browser take gzip? `gzip;q=0` says it does not.
fn takes_gzip(asked: &HeaderMap) -> bool {
    let accepted = asked.get(header::ACCEPT_ENCODING);
    let Some(accepted) = accepted.and_then(|v| v.to_str().ok()) else {
        return false;
    };
    accepted.split(',').any(|one| {
        let mut parts = one.split(';').map(str::trim);
        let refused = |q: &str| q.strip_prefix("q=").and_then(|n| n.parse().ok()) == Some(0.0);
        parts.next() == Some("gzip") && !parts.any(refused)
    })
}

/// Does the browser hold this content already, in either form?
fn holds(asked: &HeaderMap, tag: &str) -> bool {
    let held = asked.get(header::IF_NONE_MATCH);
    held.and_then(|v| v.to_str().ok()).is_some_and(|held| {
        held.split(',')
            .any(|one| one.trim().trim_start_matches("W/") == tag)
    })
}

fn smaller(hash: [u8; 32], data: &[u8]) -> Option<Bytes> {
    if let Some(known) = SMALLER.lock_recover().get(&hash) {
        return Some(known.clone());
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(data).ok()?;
    let body = Bytes::from(encoder.finish().ok()?);
    SMALLER.lock_recover().insert(hash, body.clone());
    Some(body)
}

#[cfg(test)]
mod tests;
