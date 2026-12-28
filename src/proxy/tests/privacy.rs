//! What crosses the relay in either direction.

use super::*;

/// The relay exists so the far end does not learn who is asking. The dashboard's cookie holds a
/// device token, and a reverse proxy writes the person's address into several headers.
#[tokio::test]
async fn nothing_that_identifies_the_person_reaches_the_other_side() {
    let echo = |headers: HeaderMap| async move { format!("{headers:?}").to_lowercase() };
    let outside = outside(Router::new().route("/echo", get(echo))).await;

    let identifying = [
        ("cookie", "token=device-secret"),
        ("authorization", "Bearer device-secret"),
        ("x-forwarded-for", "203.0.113.7"),
        ("x-real-ip", "203.0.113.7"),
        ("cf-connecting-ip", "203.0.113.7"),
        ("forwarded", "for=203.0.113.7"),
        ("referer", "https://agro.example/"),
        ("user-agent", "wanda/1.0"),
    ];
    let seen = text(outside.ask("alpha", "/echo", &identifying).await).await;

    assert!(!seen.contains("device-secret"), "{seen}");
    assert!(!seen.contains("203.0.113.7"), "{seen}");
    assert!(!seen.contains("agro.example"), "{seen}");
    assert!(seen.contains("wanda/1.0"), "{seen}");
}

/// A cookie set through the relay would land on Agro's own origin, where `token` signs someone in.
#[tokio::test]
async fn the_other_side_cannot_set_a_cookie_here() {
    let answer = || async {
        (
            [
                ("set-cookie", "token=planted"),
                ("content-type", "application/json"),
            ],
            "{}",
        )
    };
    let outside = outside(Router::new().route("/lyrics", get(answer))).await;

    for attempt in ["fetched", "cached"] {
        let response = outside.ask("alpha", "/lyrics", &[]).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.headers().get("set-cookie").is_none(), "{attempt}");
        assert_eq!(response.headers()["content-type"], "application/json");
    }
}
