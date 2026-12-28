//! How long a device token lasts.

/// How long a token may go unused before it stops working, from `AGRO_TOKEN_IDLE_DAYS`.
///
/// Idle expiry rather than absolute expiry, because the devices holding these tokens are a phone
/// and a terminal, not a browser tab: a credential that expires on a schedule makes a sync daemon
/// stop syncing at 3am for no reason a user can see. A credential that expires because nothing has
/// presented it in half a year is a device that is gone.
///
/// `0` disables it. The default is six months.
pub(super) const DEFAULT_TOKEN_IDLE_DAYS: i64 = 180;

/// Whether a token should no longer be accepted, by absolute expiry or by disuse.
///
/// Unparseable timestamps are treated as *not* expired. A corrupt column must not silently log
/// everybody out, and the sweep will not remove the row either — the mismatch stays visible rather
/// than becoming a fleet-wide outage.
pub(super) fn token_has_expired(
    expires_at: Option<&str>,
    last_used_at: Option<&str>,
    created_at: &str,
) -> bool {
    let now = chrono::Utc::now();

    if let Some(parsed) = expires_at.and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok()) {
        if parsed.with_timezone(&chrono::Utc) <= now {
            return true;
        }
    }

    let idle_days = token_idle_days();
    if idle_days == 0 {
        return false;
    }
    // `last_used_at` is NULL until the token is first presented, so a token that was minted and
    // never redeemed ages from `created_at` instead. This is the same `COALESCE` the sweep in
    // `sweep_expired_tokens` uses, and the two must agree: a token the sweep would delete must not
    // still authenticate in the window before the sweep runs.
    let Some(seen) = last_used_at
        .or(Some(created_at))
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
    else {
        return false;
    };
    (now - seen.with_timezone(&chrono::Utc)).num_days() >= idle_days
}

/// An optional absolute lifetime for newly minted tokens, from `AGRO_TOKEN_TTL_DAYS`.
///
/// Unset — the default — means no fixed expiry, because the devices holding these tokens are a
/// phone and a terminal and a sync daemon that stops working on a schedule is a support ticket.
/// Operators who want a hard ceiling can set one; idle expiry covers the common case on its own.
pub(super) fn token_ttl_days() -> Option<i64> {
    std::env::var("AGRO_TOKEN_TTL_DAYS")
        .ok()
        .and_then(|v| v.trim().parse::<i64>().ok())
        .filter(|d| *d > 0)
}

pub(super) fn token_idle_days() -> i64 {
    std::env::var("AGRO_TOKEN_IDLE_DAYS")
        .ok()
        .and_then(|v| v.trim().parse::<i64>().ok())
        .filter(|d| *d >= 0)
        .unwrap_or(DEFAULT_TOKEN_IDLE_DAYS)
}
