//! Tying an account from before to a person, with its passphrase, once.

use super::*;
use crate::audit::{Event, Record};
use crate::db::kolbxyz::Person;
use crate::login::{authenticate, Attempt, Purpose};
use axum::extract::{ConnectInfo, State};
use serde::Deserialize;

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LinkBody {
    username: String,
    passphrase: String,
    /// The second factor, when the account has one, or a recovery code. Asked for as in
    /// `POST /api/v1/login`.
    #[serde(default)]
    totp_code: Option<String>,
}

/// `POST /api/v1/kolbxyz/link` — ties an existing account to whoever arrived.
///
/// Afterwards its passphrase signs nobody in any more. Its devices stay signed in.
#[utoipa::path(
    post,
    path = "/api/v1/kolbxyz/link",
    tag = "kolbxyz",
    request_body = LinkBody,
    responses(
        (status = 200, description = "The next step, as `GET /api/v1/kolbxyz/arrival` gives it"),
        (status = 400, description = "`start_again`", body = crate::openapi::ApiError),
        (status = 401, description = "The passphrase or the second factor, answered as \
                                       `POST /api/v1/login` answers them", body = crate::openapi::ApiError),
        (status = 403, description = "`not_proved`: they came in with their recovery code", body = crate::openapi::ApiError),
        (status = 409, description = "`already_linked`", body = crate::openapi::ApiError),
        (status = 429, description = "Too many attempts", body = crate::openapi::ApiError),
    ),
)]
pub async fn link(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<LinkBody>,
) -> Result<Response, Refused> {
    let kolbxyz = enter(&state, peer, &headers)?;
    let (person, recovered) = arrival::look(kolbxyz, &headers, |arrival| {
        let finished = &arrival.finished;
        (finished.user.clone(), finished.sign_in.recovered)
    })?;
    if recovered {
        return Err(Refused::NotProved);
    }
    if state.db.account_for_kolbxyz(&person.id)?.is_some() {
        return Err(Refused::AlreadyLinked);
    }
    let address = crate::login::client_ip(peer, &headers);
    let attempt = Attempt {
        username: &body.username,
        passphrase: &body.passphrase,
        totp_code: body.totp_code.as_deref(),
        address: &address,
    };
    let account = match authenticate(&state, attempt, Purpose::Link).await {
        Ok(account) => account,
        Err(answer) => return Ok(*answer),
    };
    tie(&state, &account.username, &person, Some(&address))?;
    Ok(arrival::next(&state, kolbxyz, &headers)?.into_response())
}

/// Records a link that has been proved from both ends.
pub(super) fn tie(
    state: &AppState,
    username: &str,
    person: &Person,
    address: Option<&str>,
) -> Result<(), Refused> {
    state.db.link_kolbxyz(username, person)?;
    let record = Record::new()
        .user(username)
        .detail(format!("kolbxyz subject {}", person.id));
    state.db.record_event(
        Event::IdentityLinked,
        match address {
            Some(address) => record.ip(address),
            None => record,
        },
    );
    Ok(())
}
