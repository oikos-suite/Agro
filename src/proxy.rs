//! The privacy relay: metadata lookups made by the server so that the site asked never sees who is
//! asking.
//!
//! A server that fetches addresses for other people is worth abusing, so what it will do is narrow
//! on every side: which hosts, at every redirect; which headers, in both directions; and how much
//! one account can have fetched, held in memory or stored. See [`upstream`].

use crate::auth::AuthedUser;
use crate::db::Db;
use crate::AppState;
use axum::{
    body::Body,
    extract::{Extension, Request, State},
    http::{header, HeaderMap, HeaderName, Method, StatusCode},
    response::{IntoResponse, Response},
};
use std::collections::HashMap;

mod upstream;
use upstream::Answer;
pub use upstream::Upstream;

/// How long an answer is served to whoever else asks for the same address.
const CACHE_TTL_SECS: i64 = 24 * 60 * 60;

/// A lookup is a query string or a few fields.
const MAX_REQUEST_BYTES: usize = 1024 * 1024;

/// Whitelisted external domains allowed through the privacy relay.
const ALLOWED_PROXY_DOMAINS: &[&str] = &["archive.org", "lrclib.net", "nyaa.si"];

/// Strictly verifies that `host` is one of the allowed domains or a valid subdomain thereof.
///
/// Prevents SSRF attacks where malicious hosts (e.g. `evil-archive.org.attacker.com`) could
/// bypass substring matching.
pub fn is_allowed_proxy_domain(host: &str) -> bool {
    let host = host.trim().to_ascii_lowercase();
    if host.is_empty() {
        return false;
    }
    ALLOWED_PROXY_DOMAINS
        .iter()
        .any(|&d| host == d || host.ends_with(&format!(".{d}")))
}

/// Documented as `GET` only: the real route is mounted with `axum::routing::any(...)` in
/// `main.rs` and accepts every HTTP method, but utoipa requires one method per path item and
/// Swagger UI has no way to represent "any method" anyway. Do not read this as a signal that the
/// route could be narrowed to GET without checking `main.rs`'s route registration first.
#[utoipa::path(
    get,
    path = "/api/v1/proxy",
    tag = "proxy",
    security(("bearer_token" = [])),
    description = "Passthrough proxy to an allow-listed metadata/lyrics host (see \
                   `is_allowed_proxy_domain`). Accepts any HTTP method. The target URL is given \
                   in the `X-Agro-Proxy-Url` request header, not a query parameter.",
    responses(
        (status = 200, description = "Proxied response, headers and body passed through"),
        (status = 400, description = "Missing or invalid X-Agro-Proxy-Url header"),
        (status = 403, description = "Domain not on the allow-list, or the privacy relay is disabled"),
        (status = 429, description = "This account has used the relay too much; try again later"),
        (status = 502, description = "The upstream request failed"),
    ),
)]
pub async fn proxy_handler(
    State(state): State<AppState>,
    Extension(user): Extension<AuthedUser>,
    headers: HeaderMap,
    req: Request<Body>,
) -> Response {
    let target = match headers.get("X-Agro-Proxy-Url").map(|v| v.to_str()) {
        Some(Ok(target)) => target,
        Some(Err(_)) => {
            return (StatusCode::BAD_REQUEST, "Invalid X-Agro-Proxy-Url").into_response()
        }
        None => return (StatusCode::BAD_REQUEST, "Missing X-Agro-Proxy-Url").into_response(),
    };
    let Ok(url) = reqwest::Url::parse(target) else {
        return (StatusCode::BAD_REQUEST, "Invalid URL").into_response();
    };
    if !url.host_str().is_some_and(is_allowed_proxy_domain) {
        return (StatusCode::FORBIDDEN, "Domain not allowed for proxying").into_response();
    }

    let method = req.method().clone();
    let cacheable = method == Method::GET;
    if cacheable {
        if let Some(answer) = stored_answer(&state.db, target) {
            return answer.into_response();
        }
    }

    // After the cache, because an answer already here costs nobody anything.
    if !state.proxy.admits(user.username()) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            [(header::RETRY_AFTER, "300")],
            "Too many relayed requests; try again in a few minutes",
        )
            .into_response();
    }

    let Ok(body) = axum::body::to_bytes(req.into_body(), MAX_REQUEST_BYTES).await else {
        return (StatusCode::PAYLOAD_TOO_LARGE, "Payload too large").into_response();
    };
    match state.proxy.fetch(method, url, &headers, body).await {
        Ok(answer) => {
            if cacheable && state.proxy.may_store(user.username(), &answer) {
                store_answer(&state.db, target, &answer);
            }
            answer.into_response()
        }
        Err(e) => (StatusCode::BAD_GATEWAY, format!("Proxy error: {e}")).into_response(),
    }
}

impl IntoResponse for Answer {
    fn into_response(self) -> Response {
        (self.status, self.headers, self.body).into_response()
    }
}

/// The answer kept for this address, if there is one that can still be served.
///
/// Filtered again on the way out: rows written before answers were filtered hold whatever the
/// other side sent.
fn stored_answer(db: &Db, url: &str) -> Option<Answer> {
    let (headers, body) = db.get_cached_proxy(url).ok().flatten()?;
    let headers: HashMap<String, String> = serde_json::from_str(&headers).ok()?;
    let headers = headers
        .iter()
        .filter_map(|(name, value)| Some((name.parse().ok()?, value.parse().ok()?)))
        .filter(|(name, _): &(HeaderName, _)| upstream::is_answer_header(name))
        .collect();
    Some(Answer {
        status: StatusCode::OK,
        headers,
        body: body.into(),
    })
}

fn store_answer(db: &Db, url: &str, answer: &Answer) {
    let headers: HashMap<&str, &str> = answer
        .headers
        .iter()
        .filter_map(|(name, value)| Some((name.as_str(), value.to_str().ok()?)))
        .collect();
    let expires_at = chrono::Utc::now().timestamp() + CACHE_TTL_SECS;
    let stored = serde_json::to_string(&headers)
        .map_err(|e| e.to_string())
        .and_then(|headers| {
            db.set_cached_proxy(url, &headers, &answer.body, expires_at)
                .map_err(|e| e.to_string())
        });
    if let Err(e) = stored {
        tracing::warn!("could not keep a relayed answer: {e}");
    }
}

#[cfg(test)]
mod tests;
