//! Ties a flow to the browser that started it.
//!
//! An unguessable, single-use `state` proves that *a* flow was started here, not who started it.
//! Someone could begin one, stop before the last step and have another person open the final
//! address, which would sign that person in to an account that is not theirs (RFC 9700, section
//! 4.7). A cookie set on the way out and read on the way back is what tells the two apart.

use super::flow::FLOW_TTL;
use super::Config;
use crate::credentials::secure_eq;
use axum::http::{header, HeaderMap};

/// The `Set-Cookie` that marks this browser with `mark`.
///
/// `Lax`, because the way back is a link followed from the provider's site.
pub(super) fn marking_cookie(config: &Config, mark: &str) -> String {
    let secure = if is_https(config) { "; Secure" } else { "" };
    format!(
        "{}={mark}; Path=/; Max-Age={}; HttpOnly; SameSite=Lax{secure}",
        cookie_name(config),
        FLOW_TTL.as_secs(),
    )
}

/// The marks this browser carries. More than one only if somebody planted another.
fn marks<'a>(config: &Config, headers: &'a HeaderMap) -> impl Iterator<Item = &'a str> {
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

/// Whether the browser making this request carries `mark`.
pub(super) fn carries_mark(config: &Config, headers: &HeaderMap, mark: &str) -> bool {
    marks(config, headers).any(|found| secure_eq(found, mark))
}

pub(super) fn mark_of<'a>(config: &Config, headers: &'a HeaderMap) -> Option<&'a str> {
    marks(config, headers).next()
}

/// `__Host-` keeps any other site under the same domain from planting the cookie. Browsers only
/// honour it over https, so a server reached by plain address on a home network goes without.
fn cookie_name(config: &Config) -> &'static str {
    if is_https(config) {
        "__Host-agro_oidc"
    } else {
        "agro_oidc"
    }
}

fn is_https(config: &Config) -> bool {
    config.redirect_uri.starts_with("https://")
}
