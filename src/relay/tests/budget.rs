//! What one account can move through the relay in a day.

use super::*;

use crate::db::identity::{AccountState, Role};
use crate::db::jam::JamMode;
use crate::db::{Db, NodeName};
use axum::body::Body;
use axum::extract::Path;
use axum::response::Response;
use futures_util::StreamExt;

const LIMIT: u64 = 256 * 1024;
const CHUNK: usize = 64 * 1024;

/// `host` holds the music and `guest` is a friend who listens, with a relay limit to run into.
fn friends() -> AppState {
    let db = Db::new_in_memory().unwrap();
    for user in ["host", "guest"] {
        db.create_account(user, "passphrase", Role::Member, AccountState::Active)
            .unwrap();
        let device = format!("{user}-phone");
        db.upsert_node(&device, user, NodeName::Set(&device), "wanda", None, None)
            .unwrap();
    }
    db.send_friend_request("host", "guest").unwrap();
    db.accept_friend_request("guest", "host").unwrap();
    let mut state = crate::login::tests::test_state(db);
    state.relay_hub = RelayHub::with_budget(Budget::new(Some(LIMIT), Some(LIMIT / 4)));
    state
}

fn signed_in(state: &AppState, username: &str) -> axum::Extension<AuthedUser> {
    axum::Extension(AuthedUser {
        account: state.db.account(username).unwrap().unwrap(),
        device_label: String::new(),
        token_hash: String::new(),
    })
}

/// Asks for a track from `from`'s phone to `to`'s, or to a jam when there is one.
async fn open(state: &AppState, from: &str, to: &str, jam: Option<&str>) -> Response {
    let asking = if jam.is_some() { from } else { to };
    open_relay(
        State(state.clone()),
        signed_in(state, asking),
        Json(OpenRelayRequest {
            jam_id: jam.map(str::to_string),
            listener_public_key: None,
            content_hash: "hash123".to_string(),
            from_device: format!("{from}-phone"),
            to_device: format!("{to}-phone"),
        }),
    )
    .await
}

async fn session_id(response: Response) -> String {
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), CHUNK)
        .await
        .unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    body["sessionId"].as_str().unwrap().to_string()
}

fn audio(chunks: usize) -> Body {
    let chunk = Bytes::from(vec![0u8; CHUNK]);
    let chunks = std::iter::repeat_n(chunk, chunks).map(Ok::<_, std::io::Error>);
    Body::from_stream(futures_util::stream::iter(chunks))
}

async fn send(state: &AppState, username: &str, id: &str, chunks: usize) -> StatusCode {
    let sending = send_relay(
        State(state.clone()),
        signed_in(state, username),
        Path(id.to_string()),
        axum::http::HeaderMap::new(),
        audio(chunks),
    );
    tokio::time::timeout(std::time::Duration::from_secs(5), sending)
        .await
        .expect("a sender is never left waiting on a transfer that is over")
        .status()
}

async fn receive(state: &AppState, username: &str, id: &str) -> Response {
    receive_relay(
        State(state.clone()),
        signed_in(state, username),
        Path(id.to_string()),
    )
    .await
}

/// How much arrived, and whether the stream ended the way a complete one does.
async fn drain(response: Response) -> (usize, bool) {
    let mut stream = response.into_body().into_data_stream();
    let mut received = 0;
    while let Some(chunk) = stream.next().await {
        match chunk {
            Ok(bytes) => received += bytes.len(),
            Err(_) => return (received, false),
        }
    }
    (received, true)
}

/// Relays `chunks` from the host's phone to the guest's.
async fn transfer(state: &AppState, chunks: usize) -> (usize, bool) {
    let id = session_id(open(state, "host", "guest", None).await).await;
    let received = receive(state, "guest", &id).await;
    assert_eq!(received.status(), StatusCode::OK);
    let (_, received) = tokio::join!(send(state, "host", &id, chunks), drain(received));
    received
}

#[tokio::test]
async fn a_transfer_within_the_limit_is_untouched() {
    let state = friends();
    assert_eq!(transfer(&state, 4).await, (4 * CHUNK, true));
}

/// Cut short with an error and not a clean end, or the device would file half a track as a whole
/// one, and the server would tell the other devices it is held there.
#[tokio::test]
async fn a_transfer_past_the_limit_fails_rather_than_ending() {
    let state = friends();
    assert_eq!(transfer(&state, 32).await, (LIMIT as usize, false));

    let held = state
        .db
        .device_holding_hashes("guest", "guest-phone")
        .unwrap();
    assert!(held.is_empty(), "{held:?}");
    let next = open(&state, "host", "guest", None).await;
    assert_eq!(next.status(), StatusCode::TOO_MANY_REQUESTS);
}

/// The limit belongs to whoever asks. Charging the device that answers would let a friend use up
/// somebody else's day.
#[tokio::test]
async fn being_asked_for_a_track_costs_the_sender_nothing() {
    let state = friends();
    transfer(&state, 32).await;

    let mine = open(&state, "guest", "host", None).await;

    assert_eq!(mine.status(), StatusCode::OK);
}

#[tokio::test]
async fn an_account_without_a_quota_has_no_limit_here_either() {
    let state = friends();
    state.db.set_account_quota("guest", 0).unwrap();
    assert_eq!(transfer(&state, 32).await, (32 * CHUNK, true));
}

/// Nobody has to be listening for a jam upload to be read, so without this it would be a way to
/// send the server bytes for as long as one likes.
#[tokio::test]
async fn a_jam_upload_is_charged_to_the_host() {
    let state = friends();
    let jam = state.db.create_jam("host", JamMode::Open).unwrap();
    let id = session_id(open(&state, "host", "", Some(&jam.id)).await).await;

    let sent = send(&state, "host", &id, 32).await;

    assert_eq!(sent, StatusCode::TOO_MANY_REQUESTS);
    let next = open(&state, "host", "", Some(&jam.id)).await;
    assert_eq!(next.status(), StatusCode::TOO_MANY_REQUESTS);
}

/// One listener running out is that listener's business: the session stays for everyone else.
#[tokio::test]
async fn a_jam_listener_past_the_limit_is_refused_alone() {
    let state = friends();
    transfer(&state, 32).await;
    let jam = state.db.create_jam("host", JamMode::Open).unwrap();
    state.db.join_jam(&jam.id, "guest").unwrap();
    let id = session_id(open(&state, "host", "", Some(&jam.id)).await).await;

    let refused = receive(&state, "guest", &id).await;

    assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(send(&state, "host", &id, 1).await, StatusCode::OK);
}

/// A new account has its own, lower limit until an administrator vouches for it.
#[tokio::test]
async fn a_new_account_runs_out_sooner() {
    let state = friends();
    state
        .db
        .set_account_trust("guest", crate::db::identity::Trust::New)
        .unwrap();
    let quarter = (LIMIT / 4) as usize;
    let spends = |bytes| {
        let account = state.db.account("guest").unwrap().unwrap();
        state.relay_hub.budget.spend(&account, bytes)
    };
    assert!(spends(quarter));
    assert!(!spends(1024));
    state
        .db
        .set_account_trust("guest", crate::db::identity::Trust::Trusted)
        .unwrap();
    assert!(spends(quarter));
}
