//! A socket ends when the credential that opened it stops being valid.
//!
//! Driven over a real connection, against the real router: the socket authenticates once, so
//! nothing below the transport can show whether it is let go of afterwards.

use super::*;
use crate::auth::{AuthedUser, SetupToken};
use crate::db::identity::{AccountState, Role};
use crate::db::Db;
use crate::schema::AgroSchema;
use crate::AppState;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

struct Server {
    address: std::net::SocketAddr,
    schema: AgroSchema,
    db: Db,
}

async fn server() -> Server {
    let db = Db::new_in_memory().unwrap();
    db.create_account("alpha", "admin-pass", Role::Admin, AccountState::Active)
        .unwrap();
    db.create_account("beta", "member-pass", Role::Member, AccountState::Active)
        .unwrap();

    let state: AppState = crate::login::tests::test_state(db.clone());
    let schema = crate::app_schema::build(&state, SetupToken::for_fresh_server(1));
    let app = crate::routes::build(state, schema.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    });
    Server {
        address,
        schema,
        db,
    }
}

impl Server {
    /// Opens a socket the way a client does, with the token on the handshake when there is one.
    async fn connect(&self, token: Option<&str>) -> TcpStream {
        let mut stream = TcpStream::connect(self.address).await.unwrap();
        let authorization = token
            .map(|token| format!("Authorization: Bearer {token}\r\n"))
            .unwrap_or_default();
        let request = format!(
            "GET /ws/sync HTTP/1.1\r\nHost: agro\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\
             {authorization}\r\n"
        );
        stream.write_all(request.as_bytes()).await.unwrap();

        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(stream.read_u8().await.unwrap());
        }
        assert!(
            head.starts_with(b"HTTP/1.1 101"),
            "{}",
            String::from_utf8_lossy(&head)
        );
        stream
    }

    async fn run_as(&self, username: &str, token: &str, document: &str) {
        let request = async_graphql::Request::new(document).data(AuthedUser {
            account: self.db.account(username).unwrap().unwrap(),
            device_label: String::new(),
            token_hash: crate::credentials::hash_token(token),
        });
        let response = self.schema.execute(request).await;
        assert!(response.errors.is_empty(), "{:?}", response.errors);
    }
}

/// One masked text frame, as a client has to send it. The mask is zero, so the payload is itself.
fn text_frame(payload: &str) -> Vec<u8> {
    let length = u8::try_from(payload.len()).unwrap();
    assert!(length < 126, "these tests only send short frames");
    let mut frame = vec![0x81, 0x80 | length, 0, 0, 0, 0];
    frame.extend_from_slice(payload.as_bytes());
    frame
}

/// Whether the server lets go of this socket, reading past anything it still had to say.
async fn is_closed_within(stream: &mut TcpStream, wait: Duration) -> bool {
    let mut buffer = [0u8; 1024];
    tokio::time::timeout(wait, async {
        while matches!(stream.read(&mut buffer).await, Ok(read) if read > 0) {}
    })
    .await
    .is_ok()
}

/// Well under the periodic check, so these can only pass because the change itself was announced.
const AT_ONCE: Duration = Duration::from_secs(5);
const STAYS_OPEN: Duration = Duration::from_millis(500);

#[tokio::test]
async fn suspending_an_account_ends_its_open_sockets() {
    let server = server().await;
    let admin = server.db.mint_device_token("alpha", "desk").unwrap();
    let member = server.db.mint_device_token("beta", "phone").unwrap();
    let mut theirs = server.connect(Some(&member)).await;
    let mut mine = server.connect(Some(&admin)).await;

    let suspend = r#"mutation { setAccountState(username: "beta", state: "suspended") { state } }"#;
    server.run_as("alpha", &admin, suspend).await;

    assert!(is_closed_within(&mut theirs, AT_ONCE).await);
    assert!(!is_closed_within(&mut mine, STAYS_OPEN).await);
}

/// The token arrives in a frame here rather than on the handshake, which is a separate path to
/// the same socket.
#[tokio::test]
async fn a_socket_that_authenticated_in_band_ends_too() {
    let server = server().await;
    let admin = server.db.mint_device_token("alpha", "desk").unwrap();
    let member = server.db.mint_device_token("beta", "phone").unwrap();
    let mut socket = server.connect(None).await;
    let auth = json!({ "msg_type": "AUTH", "payload": { "token": member } }).to_string();
    socket.write_all(&text_frame(&auth)).await.unwrap();
    assert!(!is_closed_within(&mut socket, STAYS_OPEN).await);

    let delete = r#"mutation { deleteAccount(username: "beta") }"#;
    server.run_as("alpha", &admin, delete).await;

    assert!(is_closed_within(&mut socket, AT_ONCE).await);
}

#[tokio::test]
async fn signing_out_the_other_devices_ends_only_their_sockets() {
    let server = server().await;
    let phone = server.db.mint_device_token("beta", "phone").unwrap();
    let laptop = server.db.mint_device_token("beta", "laptop").unwrap();
    let mut on_phone = server.connect(Some(&phone)).await;
    let mut on_laptop = server.connect(Some(&laptop)).await;

    let sign_out = r#"mutation { revokeAllDevices(userId: "beta") }"#;
    server.run_as("beta", &phone, sign_out).await;

    assert!(is_closed_within(&mut on_laptop, AT_ONCE).await);
    assert!(!is_closed_within(&mut on_phone, STAYS_OPEN).await);
}

#[tokio::test]
async fn revoking_one_device_ends_its_socket() {
    let server = server().await;
    let phone = server.db.mint_device_token("beta", "phone").unwrap();
    let mut socket = server.connect(Some(&phone)).await;

    let id = server.db.list_app_passwords("beta").unwrap()[0].id;
    let revoke = format!(r#"mutation {{ revokeAppPassword(userId: "beta", id: {id}) }}"#);
    server.run_as("beta", &phone, &revoke).await;

    assert!(is_closed_within(&mut socket, AT_ONCE).await);
}

#[tokio::test]
async fn changing_the_passphrase_ends_every_socket_of_the_account() {
    let server = server().await;
    let phone = server.db.mint_device_token("beta", "phone").unwrap();
    let mut socket = server.connect(Some(&phone)).await;

    let change = r#"mutation { changePassphrase(userId: "beta", currentPassphrase: "member-pass",
                    newPassphrase: "another-long-passphrase") }"#;
    server.run_as("beta", &phone, change).await;

    assert!(is_closed_within(&mut socket, AT_ONCE).await);
}

/// A token that expires, or a change nobody announced, is noticed all the same.
#[tokio::test]
async fn a_change_nobody_announced_is_noticed_by_the_periodic_check() {
    let db = Db::new_in_memory().unwrap();
    db.create_account("beta", "member-pass", Role::Member, AccountState::Active)
        .unwrap();
    let hash = crate::credentials::hash_token(&db.mint_device_token("beta", "phone").unwrap());
    let hub = WsHub::new();
    let every = Duration::from_millis(20);
    let wait = crate::ws::credential::until_revoked(&hub, &db, &hash, every);
    tokio::pin!(wait);

    let early = tokio::time::timeout(Duration::from_millis(100), &mut wait).await;
    assert!(early.is_err(), "a live token must not end the socket");

    db.revoke_all_tokens("beta", None).unwrap();
    tokio::time::timeout(AT_ONCE, wait)
        .await
        .expect("the periodic check finds it");
}
