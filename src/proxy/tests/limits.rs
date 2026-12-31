//! What one account can make the relay fetch, hold and store.

use super::*;
use crate::proxy::upstream::REQUESTS_PER_WINDOW;
use std::sync::atomic::{AtomicUsize, Ordering};

const LARGE: usize = 6 * 1024 * 1024;

#[tokio::test]
async fn an_oversized_answer_is_refused_whether_or_not_it_admits_its_size() {
    let declared = || async { vec![b'x'; LARGE] };
    let undeclared = || async {
        let piece = axum::body::Bytes::from(vec![b'x'; 64 * 1024]);
        let pieces = std::iter::repeat_n(piece, LARGE / (64 * 1024)).map(Ok::<_, std::io::Error>);
        Body::from_stream(futures_util::stream::iter(pieces))
    };
    let routes = Router::new()
        .route("/declared", get(declared))
        .route("/undeclared", get(undeclared));
    let outside = outside(routes).await;

    for path in ["/declared", "/undeclared"] {
        let response = outside.ask("alpha", path, &[]).await;
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY, "{path}");
    }
}

/// How many times the far end was asked is the thing being limited, so that is what is counted.
async fn counting(body: &'static [u8]) -> (Outside, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let seen = asked.clone();
    let answer = move || {
        seen.fetch_add(1, Ordering::SeqCst);
        async move { body }
    };
    let routes = Router::new().route("/lyrics/{track}", get(answer));
    (outside(routes).await, asked)
}

#[tokio::test]
async fn one_account_cannot_use_the_relay_without_end() {
    let (outside, asked) = counting(b"la la la").await;

    for track in 0..REQUESTS_PER_WINDOW {
        let response = outside.ask("alpha", &format!("/lyrics/{track}"), &[]).await;
        assert_eq!(response.status(), StatusCode::OK);
    }
    let refused = outside.ask("alpha", "/lyrics/one-more", &[]).await;
    assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(asked.load(Ordering::SeqCst), REQUESTS_PER_WINDOW);

    let repeated = outside.ask("alpha", "/lyrics/0", &[]).await;
    assert_eq!(repeated.status(), StatusCode::OK, "a cached answer is free");
    let other = outside.ask("beta", "/lyrics/one-more", &[]).await;
    assert_eq!(other.status(), StatusCode::OK, "somebody else's budget");
}

/// The cache is on the server's disk, and every distinct address is another row in it.
#[tokio::test]
async fn a_large_answer_is_passed_on_but_not_stored() {
    static LARGE_ANSWER: [u8; 512 * 1024] = [b'x'; 512 * 1024];
    let (outside, asked) = counting(&LARGE_ANSWER).await;

    for _ in 0..2 {
        let response = outside.ask("alpha", "/lyrics/epic", &[]).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(text(response).await.len(), LARGE_ANSWER.len());
    }

    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

/// Stored under the address alone, so an answer to one person's unusual request would otherwise
/// become everybody's answer for a day.
#[tokio::test]
async fn a_partial_answer_is_not_stored_as_the_whole_one() {
    let answer = |headers: HeaderMap| async move {
        match headers.get("range") {
            Some(_) => (StatusCode::PARTIAL_CONTENT, "la"),
            None => (StatusCode::OK, "la la la"),
        }
    };
    let outside = outside(Router::new().route("/lyrics", get(answer))).await;

    outside
        .ask("alpha", "/lyrics", &[("range", "bytes=0-1")])
        .await;

    let whole = outside.ask("beta", "/lyrics", &[]).await;
    assert_eq!(text(whole).await, "la la la");
}

#[tokio::test]
async fn a_new_account_may_ask_for_less() {
    let (outside, _) = counting(b"la la la").await;
    outside
        .state
        .db
        .set_account_trust("alpha", crate::db::identity::Trust::New)
        .unwrap();
    for track in 0..crate::trust::NEW_PROXY_REQUESTS {
        let response = outside.ask("alpha", &format!("/lyrics/{track}"), &[]).await;
        assert_eq!(response.status(), StatusCode::OK);
    }
    let refused = outside.ask("alpha", "/lyrics/one-more", &[]).await;
    assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
    let regular = outside.ask("beta", "/lyrics/one-more", &[]).await;
    assert_eq!(regular.status(), StatusCode::OK);
}
