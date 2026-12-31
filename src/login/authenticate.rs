//! Proving an account with its passphrase, and its second factor when it has one.
//!
//! Two things rest on that proof: signing in, and linking the account to a kolbxyz one. Both have
//! to be equally hard to guess at, so both go through here.

use super::*;
use crate::db::identity::{Account, AccountState};
use crate::AppState;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

/// What somebody presented, and the address it came from.
pub(crate) struct Attempt<'a> {
    pub(crate) username: &'a str,
    pub(crate) passphrase: &'a str,
    pub(crate) totp_code: Option<&'a str>,
    pub(crate) address: &'a str,
}

/// What the proof is for, which decides whose account it can be.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Purpose {
    SignIn,
    Link,
}

/// The account an attempt proves, or the answer to give instead.
pub(crate) async fn authenticate(
    state: &AppState,
    attempt: Attempt<'_>,
    purpose: Purpose,
) -> Result<Account, Box<Response>> {
    if !state.rate_limiter.allow(attempt.address) {
        return Err(too_many().into());
    }

    let username = attempt.username.trim().to_lowercase();

    // Paid before the answer, not after, and *before* the account is looked up — so an account that
    // exists and one that does not are slowed identically.
    let backoff = state.rate_limiter.backoff_for(&username);
    if !backoff.is_zero() {
        tokio::time::sleep(backoff).await;
    }

    let Ok(Some(account)) = state.db.verify_login(&username, attempt.passphrase) else {
        state.rate_limiter.note_failure(&username);
        // One answer for "no such account" and "wrong passphrase" alike. Telling them apart turns
        // this into a way to find out who has an account here.
        //
        // The *log* may distinguish them, and does — it is read by the operator, not the caller,
        // and "someone is guessing usernames that do not exist" is a different situation from
        // "someone is guessing one real account's passphrase". The attempted username is recorded
        // in `detail` because a failed login has no account to attach to; the passphrase never is.
        state.db.record_event(
            crate::audit::Event::LoginFailed,
            crate::audit::Record::new()
                .ip(attempt.address)
                .detail(format!("username={username}")),
        );
        return Err(refused("Those credentials were not accepted").into());
    };

    if purpose == Purpose::SignIn {
        if crate::kolbxyz::signs_in_with_kolbxyz(state, &account.username) {
            return Err(sent_to_kolbxyz(
                "SIGN_IN_WITH_KOLBXYZ",
                "This account signs in with kolbxyz. Sign in from the Agro dashboard.",
            )
            .into());
        }
        if account.state == AccountState::Unlinked {
            return Err(sent_to_kolbxyz(
                "LINK_FIRST",
                "Link this account to your kolbxyz account first, from the Agro dashboard.",
            )
            .into());
        }
    }
    let may_come_in = match purpose {
        Purpose::SignIn => account.state.is_active(),
        // Whatever kolbxyz has to say about an account is what linking it settles.
        Purpose::Link => state
            .db
            .may_link_kolbxyz(&account.username)
            .unwrap_or(false),
    };
    if !may_come_in {
        state.rate_limiter.note_failure(&username);
        state.db.record_event(
            crate::audit::Event::LoginFailed,
            crate::audit::Record::new()
                .user(&account.username)
                .ip(attempt.address)
                .detail(format!("account state is {}", account.state.as_str())),
        );
        return Err(refused("This account is not active yet").into());
    }

    // The second factor, checked *after* the passphrase and never before it. Asking for a code
    // first would tell an anonymous caller which usernames exist and which have 2FA enabled.
    //
    // Kept as one request/response rather than a challenge the server has to remember: a two-step
    // flow needs pending-login state, and — more importantly — the vault envelope below can only be
    // handed over in a response the client receives while it still holds the passphrase. Re-sending
    // the passphrase with the code costs one extra Argon2 verification and keeps that property.
    // Only a *confirmed* enrolment is demanded here. An admin under enforcement who has not
    // enrolled yet cannot be asked for a code they do not have — they are let in, and the GraphQL
    // gate confines them to the enrolment mutations until they finish.
    let needs_totp = state
        .db
        .totp_is_confirmed(&account.username)
        .unwrap_or(false);

    if needs_totp {
        let presented = attempt.totp_code.unwrap_or_default();
        if presented.trim().is_empty() {
            // Not a failure, and it must not be logged or counted as one.
            //
            // This is the *ordinary first step* of every 2FA login: the client cannot know a code
            // is wanted until it has asked, so it sends the passphrase alone and is told. Counting
            // it meant every single login began by spending an attempt from the anonymous bucket,
            // and any log parser watching for repeated 401s on this endpoint saw one per login —
            // which is exactly how a person doing nothing wrong ends up banned.
            tracing::info!(
                target: "agro::auth",
                stage = "second-factor-required",
                "a second factor was requested"
            );
            return Err((
                StatusCode::UNAUTHORIZED,
                [(AUTH_STAGE_HEADER, "second-factor-required")],
                Json(json!({
                    "error": "This account needs a code from its authenticator",
                    "totpRequired": true,
                })),
            )
                .into_response()
                .into());
        }

        // From here the passphrase is already proved, so these attempts belong in their own bucket
        // rather than the anonymous one they used to share.
        if !state
            .rate_limiter
            .allow_second_factor(attempt.address, &account.username)
        {
            tracing::warn!(
                target: "agro::auth",
                stage = "second-factor-throttled",
                "too many second-factor attempts"
            );
            return Err(too_many().into());
        }
        match state.db.verify_totp(&account.username, presented) {
            Ok(outcome) if outcome.is_satisfied() => {
                if outcome == crate::db::identity::TotpOutcome::AcceptedRecoveryCode {
                    state.db.record_event(
                        crate::audit::Event::RecoveryCodeUsed,
                        crate::audit::Record::new()
                            .user(&account.username)
                            .ip(attempt.address),
                    );
                }
            }
            Ok(outcome) => {
                // Deliberately *not* `note_failure`. That counter drives the per-account backoff
                // against passphrase guessing, and a wrong code from someone who already typed the
                // right passphrase is a different event: usually the owner, whose code expired
                // while they were reading it. Feeding it into the same counter meant a fumbled
                // authenticator slowed the account's real logins for the next fifteen minutes.
                //
                // It is still bounded — by `allow_second_factor` above, which cuts this off at 30
                // tries per five minutes from one address for one account.
                tracing::warn!(
                    target: "agro::auth",
                    stage = "second-factor-rejected",
                    "a second factor was rejected"
                );
                state.db.record_event(
                    crate::audit::Event::TotpFailed,
                    crate::audit::Record::new()
                        .user(&account.username)
                        .ip(attempt.address)
                        // "replayed" is worth telling apart from "wrong": it means a code that was
                        // already spent is being presented again, which is what a captured code
                        // looks like.
                        .detail(format!("{outcome:?}")),
                );
                return Err((
                    StatusCode::UNAUTHORIZED,
                    [(AUTH_STAGE_HEADER, "second-factor-rejected")],
                    Json(json!({
                        "error": "That code was not accepted",
                        "totpRequired": true,
                    })),
                )
                    .into_response()
                    .into());
            }
            Err(err) => {
                tracing::error!("could not check a second factor: {err}");
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": "could not check the second factor" })),
                )
                    .into_response()
                    .into());
            }
        }
    }

    state.rate_limiter.note_success(&username);
    Ok(account)
}

/// The right passphrase, for an account it no longer opens.
///
/// Not a failed attempt, so not tagged as one: whoever typed it is most likely its owner.
fn sent_to_kolbxyz(code: &str, message: &str) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "error": message, "code": code })),
    )
        .into_response()
}
