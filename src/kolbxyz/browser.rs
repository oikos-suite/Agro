//! The cookie that ties a sign-in to the browser it was started in.
//!
//! The same reason as [`crate::oidc`]'s: without it, someone could start a sign-in, stop before the
//! end and have another person open the last address. Here it does one thing more. Whoever has
//! arrived waits on this server under it, so that nothing that lets anyone in is ever written in an
//! address: not in the history, not in a log, not in what a page passes on.

use super::*;
use crate::credentials::secure_eq;
use axum::http::header;

/// The `Set-Cookie` that marks this browser with `mark`.
///
/// `Lax`, because the way back is a link followed from another site.
pub(super) fn marking_cookie(config: &Config, mark: &str) -> String {
    let secure = if is_https(config) { "; Secure" } else { "" };
    format!(
        "{}={mark}; Path=/; Max-Age={}; HttpOnly; SameSite=Lax{secure}",
        cookie_name(config),
        FLOW_TTL.as_secs(),
    )
}

/// The marks this browser carries. More than one only if somebody planted another.
fn marks<'a>(config: &'a Config, headers: &'a HeaderMap) -> impl Iterator<Item = &'a str> {
    let name = cookie_name(config);
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .filter(move |(found, _)| *found == name)
        .map(|(_, mark)| mark)
}

pub(super) fn carries(config: &Config, headers: &HeaderMap, mark: &str) -> bool {
    marks(config, headers).any(|found| secure_eq(found, mark))
}

pub(super) fn mark_of<'a>(config: &'a Config, headers: &'a HeaderMap) -> Option<&'a str> {
    marks(config, headers).next()
}

/// `__Host-` keeps any other site under the same domain from planting it, which matters here: the
/// kolbxyz games live on such sites. Browsers only honour it over https.
fn cookie_name(config: &Config) -> &'static str {
    if is_https(config) {
        "__Host-agro_kolbxyz"
    } else {
        "agro_kolbxyz"
    }
}

fn is_https(config: &Config) -> bool {
    config.home.starts_with("https://")
}
