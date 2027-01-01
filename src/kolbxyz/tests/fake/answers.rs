//! What it answers to each request.

use super::*;
use crate::credentials::hash_token;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use sha2::{Digest, Sha256};

pub(super) fn no(status: StatusCode, code: &str) -> Response {
    let body = json!({"error": {"code": code, "message": "For people to read."}});
    (status, Json(body)).into_response()
}

pub(super) fn stands(world: &World, id: &str) -> Response {
    let Some(someone) = world.people.get(id) else {
        return no(StatusCode::NOT_FOUND, "no_person");
    };
    match someone.stands {
        Stands::Fine => Json(json!({"user": someone.as_user(id)})).into_response(),
        Stands::Suspended(until) => {
            let mut body = json!({"error": {
                "code": "account_suspended", "message": "Suspended.",
            }});
            if let Some(until) = until {
                body["until"] = json!(until);
            }
            (StatusCode::FORBIDDEN, Json(body)).into_response()
        }
        Stands::Deleted => no(StatusCode::GONE, "account_deleted"),
        Stands::Unheard => no(StatusCode::NOT_FOUND, "no_person"),
    }
}

fn bearer(headers: &HeaderMap) -> &str {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok()?.strip_prefix("Bearer "))
        .unwrap_or_default()
}

/// The refusals that come before any other: it is down, or the key is not the app's.
pub(super) fn turned_away(world: &World, headers: &HeaderMap, needs_key: bool) -> Option<Response> {
    if world.down {
        // What a proxy in front of it says, which is nobody's JSON.
        return Some((StatusCode::BAD_GATEWAY, "Bad gateway").into_response());
    }
    (needs_key && bearer(headers) != KEY).then(|| no(StatusCode::UNAUTHORIZED, "wrong_key"))
}

pub(super) async fn finish(
    State(account): State<FakeAccount>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let mut world = account.world.lock_recover();
    if let Some(refusal) = turned_away(&world, &headers, true) {
        return refusal;
    }
    let text = |key: &str| body[key].as_str().unwrap().to_string();
    assert_eq!(text("app"), "agro");
    assert!(text("device").chars().count() <= 40);
    let challenge = crate::oidc::base64url(&Sha256::digest(text("verifier").as_bytes()));
    let code = world.codes.remove(&text("code"));
    let Some(code) = code.filter(|code| code.challenge == challenge) else {
        return no(StatusCode::BAD_REQUEST, "start_again");
    };
    let answer = stands(&world, &code.who);
    if answer.status() != StatusCode::OK {
        return answer;
    }
    let token = format!("token-{}", uuid::Uuid::new_v4());
    world.tokens.insert(hash_token(&token), code.who.clone());
    let at = chrono::Utc::now().timestamp_millis() - code.how.seconds_ago * 1000;
    Json(json!({
        "user": world.people[&code.who].as_user(&code.who),
        "signIn": {"at": at, "recovered": code.how.recovered},
        "accountCreated": "2026-12-28",
        "token": token,
    }))
    .into_response()
}

pub(super) async fn user(State(account): State<FakeAccount>, headers: HeaderMap) -> Response {
    let world = account.world.lock_recover();
    if let Some(refusal) = turned_away(&world, &headers, false) {
        return refusal;
    }
    match world.tokens.get(&hash_token(bearer(&headers))) {
        // Whoever is not in the copy that was put back has no sign-ins in it either.
        Some(who) if world.people[who].stands != Stands::Unheard => stands(&world, who),
        _ => no(StatusCode::UNAUTHORIZED, "signed_out"),
    }
}

pub(super) async fn sign_out(State(account): State<FakeAccount>, headers: HeaderMap) -> Response {
    let mut world = account.world.lock_recover();
    if let Some(refusal) = turned_away(&world, &headers, false) {
        return refusal;
    }
    match world.tokens.remove(&hash_token(bearer(&headers))) {
        Some(_) => Json(json!({})).into_response(),
        None => no(StatusCode::UNAUTHORIZED, "signed_out"),
    }
}

pub(super) async fn changes(
    State(account): State<FakeAccount>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, usize>>,
) -> Response {
    let mut world = account.world.lock_recover();
    if let Some(refusal) = turned_away(&world, &headers, true) {
        return refusal;
    }
    let next = world.changes.len();
    let since = query.get("since").copied().unwrap_or(next);
    // From a copy put back since: it does not know what this server has already heard.
    let missed = since > next;
    let changes: Vec<Value> = world.changes[since.min(next)..]
        .iter()
        .map(|user| json!({"user": user, "at": 1}))
        .collect();
    let mut answer = json!({"changes": changes, "next": next});
    if std::mem::take(&mut world.everyone) || missed {
        answer["everyone"] = json!(true);
    }
    if !world.between.unheard_of {
        answer["friends"] = json!(true);
    }
    Json(answer).into_response()
}

pub(super) async fn person(
    State(account): State<FakeAccount>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let world = account.world.lock_recover();
    if let Some(refusal) = turned_away(&world, &headers, true) {
        return refusal;
    }
    let answer = stands(&world, &id);
    if answer.status() != StatusCode::OK || world.between.unheard_of {
        return answer;
    }
    let user = world.people[&id].as_user(&id);
    Json(json!({"user": user, "friends": world.between.lists(&id)})).into_response()
}

/// What the languages of the real one are, as far as Agro is concerned.
const LANGUAGES: [&str; 2] = ["en", "fr"];

pub(super) async fn speak(
    State(account): State<FakeAccount>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let refusal = turned_away(&account.world.lock_recover(), &headers, true);
    if let Some(refusal) = refusal {
        return refusal;
    }
    let language = body["language"].as_str().unwrap();
    if !LANGUAGES.contains(&language) {
        return no(StatusCode::BAD_REQUEST, "bad_request");
    }
    account.speaks(&id, language);
    Json(json!({"language": language})).into_response()
}
