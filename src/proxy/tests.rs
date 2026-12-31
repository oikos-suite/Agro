use super::*;
use crate::db::identity::{AccountState, Role};
use crate::db::Db;
use axum::routing::get;
use axum::Router;
use std::sync::Arc;

#[test]
fn allowed_domains_pass() {
    assert!(is_allowed_proxy_domain("archive.org"));
    assert!(is_allowed_proxy_domain("ia8000.us.archive.org"));
    assert!(is_allowed_proxy_domain("lrclib.net"));
    assert!(is_allowed_proxy_domain("api.lrclib.net"));
    assert!(is_allowed_proxy_domain("nyaa.si"));
    assert!(is_allowed_proxy_domain("s.nyaa.si"));
}

#[test]
fn malicious_domains_and_ssrf_attacks_are_rejected() {
    assert!(!is_allowed_proxy_domain("evil-archive.org.attacker.com"));
    assert!(!is_allowed_proxy_domain("archive.org.attacker.com"));
    assert!(!is_allowed_proxy_domain("fake-lrclib.net"));
    assert!(!is_allowed_proxy_domain("lrclib.net.evil.com"));
    assert!(!is_allowed_proxy_domain("attacker.nyaa.si.fake"));
    assert!(!is_allowed_proxy_domain("google.com"));
    assert!(!is_allowed_proxy_domain("127.0.0.1"));
    assert!(!is_allowed_proxy_domain("localhost"));
    assert!(!is_allowed_proxy_domain(""));
}

/// A stand-in for the outside world: every host the tests name resolves to this one server.
struct Outside {
    state: AppState,
    port: u16,
}

const REFUSED_HOST: &str = "internal.example";

async fn outside(routes: Router) -> Outside {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, routes).await.unwrap() });

    let db = Db::new_in_memory().unwrap();
    for name in ["alpha", "beta"] {
        db.create_account(name, "open sesame", Role::Member, AccountState::Active)
            .unwrap();
    }
    let mut state = crate::login::tests::test_state(db);
    let resolving_here = reqwest::Client::builder()
        .no_proxy()
        .resolve("lrclib.net", address)
        .resolve("api.lrclib.net", address)
        .resolve(REFUSED_HOST, address);
    state.proxy = Arc::new(Upstream::from_builder(resolving_here).unwrap());
    Outside {
        state,
        port: address.port(),
    }
}

impl Outside {
    fn url(&self, host: &str, path: &str) -> String {
        format!("http://{host}:{}{path}", self.port)
    }

    async fn ask(&self, username: &str, path: &str, extra: &[(&str, &str)]) -> Response {
        let mut headers = HeaderMap::new();
        let target = self.url("lrclib.net", path);
        headers.insert("x-agro-proxy-url", target.parse().unwrap());
        for (name, value) in extra {
            let name: axum::http::HeaderName = name.parse().unwrap();
            headers.insert(name, value.parse().unwrap());
        }
        let user = AuthedUser {
            account: self.state.db.account(username).unwrap().unwrap(),
            device_label: String::new(),
            token_hash: String::new(),
        };
        proxy_handler(
            State(self.state.clone()),
            Extension(user),
            headers,
            Request::new(Body::empty()),
        )
        .await
    }
}

async fn text(response: Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

mod limits;
mod privacy;
mod redirects;
