//! The whole way round, over HTTP: this server's real router on one side, a stand-in for the
//! kolbxyz account on the other, and a browser that keeps its one cookie.

use super::*;
use crate::db::identity::{AccountState, Role};
use crate::db::Db;
use crate::sealing::Sealer;
use fake::{FakeAccount, NOW};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

mod contract;
mod fake;
mod friends;
mod language;
mod linking;
mod newcomers;
mod opening;
mod proving;
mod signing_in;
mod wanda;
mod watching;

const PASSPHRASE: &str = "four-word-pass-phrase";

struct Server {
    url: String,
    db: Db,
    state: AppState,
    account: FakeAccount,
}

/// A server with `alpha`, who administers it, and `beta`, both from before the link.
async fn server() -> Server {
    server_with(|_| {}).await
}

async fn server_with(change: impl FnOnce(&mut Config)) -> Server {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let account = FakeAccount::start().await;
    let db = Db::new_in_memory().unwrap();
    for (name, role) in [("alpha", Role::Admin), ("beta", Role::Member)] {
        db.create_account(name, PASSPHRASE, role, AccountState::Active)
            .unwrap();
    }
    let mut config = Config {
        account: account.url.clone(),
        app: "agro".into(),
        key: fake::KEY.into(),
        home: url.clone(),
        link_days: Some(60),
        newcomers: Some(AccountState::Active),
        sealer: Sealer::new("a-key-for-these-tests-only").unwrap(),
    };
    change(&mut config);
    db.set_kolbxyz_on(true).unwrap();
    let state = AppState {
        kolbxyz: Some(Arc::new(Kolbxyz::new(config).unwrap())),
        ..crate::login::tests::test_state(db.clone())
    };
    let schema = crate::app_schema::build(&state, state.setup_token.clone());
    let app = crate::routes::build(state.clone(), schema)
        .into_make_service_with_connect_info::<SocketAddr>();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    Server {
        url,
        db,
        state,
        account,
    }
}

impl Server {
    fn browser(&self) -> Browser<'_> {
        Browser {
            server: self,
            cookie: None,
            device: None,
        }
    }

    /// A person whose account here, `username`, is already linked.
    fn linked(&self, username: &str) -> String {
        let id = self.account.knows(username);
        let person = crate::db::kolbxyz::Person::for_tests(&id, username);
        self.db.link_kolbxyz(username, &person).unwrap();
        id
    }

    async fn passphrase_sign_in(&self, username: &str) -> (StatusCode, Value) {
        let body = json!({"username": username, "passphrase": PASSPHRASE});
        self.browser().post("/api/v1/login", body).await
    }

    /// Whether a device token still opens anything, asked the way a client would.
    async fn lets_in(&self, token: &str) -> bool {
        let answer = client()
            .post(format!("{}/graphql", self.url))
            .bearer_auth(token)
            .json(&json!({"query": "{ me { username } }"}))
            .send()
            .await
            .unwrap();
        answer.status() == StatusCode::OK
    }

    async fn tick(&self) -> Result<(), account::No> {
        let kolbxyz = self.state.kolbxyz.as_deref().unwrap();
        watch::tick(&self.state, kolbxyz).await
    }
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap()
}

struct Browser<'a> {
    server: &'a Server,
    cookie: Option<String>,
    /// The device token of the dashboard that is signed in here, in the cookie it keeps it in.
    device: Option<String>,
}

impl Browser<'_> {
    fn cookies(&self) -> String {
        let device = self.device.as_ref().map(|token| format!("token={token}"));
        let all: Vec<String> = self.cookie.iter().cloned().chain(device).collect();
        all.join("; ")
    }

    async fn open(&self, address: &str) -> reqwest::Response {
        let address = match address.starts_with('/') {
            true => format!("{}{address}", self.server.url),
            false => address.to_string(),
        };
        let request = client().get(address).header("cookie", self.cookies());
        request.send().await.unwrap()
    }

    /// Follows a link, and says where it ends up being sent.
    async fn follow(&mut self, address: &str) -> String {
        let answer = self.open(address).await;
        assert!(answer.status().is_redirection(), "{}", answer.status());
        if let Some(set) = answer.headers().get("set-cookie") {
            let set = set.to_str().unwrap();
            assert!(set.contains("HttpOnly; SameSite=Lax"), "{set}");
            self.cookie = Some(set.split(';').next().unwrap().to_string());
        }
        answer.headers()["location"].to_str().unwrap().to_string()
    }

    /// Leaves for the kolbxyz account from `start` and comes back as `who`.
    async fn arrive(&mut self, start: &str, who: &str, how: fake::SignsIn) -> String {
        let away = self.follow(start).await;
        let back = self.server.account.says_yes(&away, who, how);
        self.follow(&back).await
    }

    async fn sign_in_as(&mut self, who: &str) {
        let at = self.arrive("/api/v1/kolbxyz/start", who, NOW).await;
        assert_eq!(at, "/#kolbxyz");
    }

    async fn post(&self, path: &str, body: Value) -> (StatusCode, Value) {
        self.send(
            client()
                .post(format!("{}{path}", self.server.url))
                .json(&body),
        )
        .await
    }

    async fn get(&self, path: &str) -> (StatusCode, Value) {
        self.send(client().get(format!("{}{path}", self.server.url)))
            .await
    }

    async fn send(&self, request: reqwest::RequestBuilder) -> (StatusCode, Value) {
        let request = request.header("cookie", self.cookies());
        let answer = request.send().await.unwrap();
        (answer.status(), answer.json().await.unwrap_or_default())
    }

    /// What the page is told to ask next.
    async fn step(&self) -> Value {
        let (status, step) = self.get("/api/v1/kolbxyz/arrival").await;
        assert_eq!(status, StatusCode::OK, "{step}");
        step
    }

    /// Ends the sign-in: the device token the page keeps.
    async fn token(&self) -> String {
        let (status, body) = self.post("/api/v1/kolbxyz/session", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["token"].as_str().unwrap().to_string()
    }
}

/// The refusal itself, for the many places that expect one.
fn refused(answer: &(StatusCode, Value)) -> &str {
    assert!(!answer.0.is_success(), "{answer:?}");
    answer.1["error"].as_str().unwrap_or_default()
}
