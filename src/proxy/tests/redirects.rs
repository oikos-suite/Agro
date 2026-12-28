//! The allow-list has to hold for where a request ends up, not only for where it starts.

use super::*;
use axum::response::Redirect;

#[tokio::test]
async fn a_redirect_off_the_allow_list_is_not_followed() {
    let leave = |headers: HeaderMap| async move {
        let host = headers["host"].to_str().unwrap().to_string();
        Redirect::temporary(&format!(
            "http://{}/inside",
            host.replace("lrclib.net", REFUSED_HOST)
        ))
    };
    let routes = Router::new()
        .route("/leave", get(leave))
        .route("/inside", get(|| async { "for this network only" }));
    let outside = outside(routes).await;

    let response = outside.ask("alpha", "/leave", &[]).await;

    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    assert!(!text(response).await.contains("for this network only"));
}

/// archive.org answers a download with a redirect to one of its own machines.
#[tokio::test]
async fn a_redirect_within_the_allow_list_is_followed() {
    let hop = |headers: HeaderMap| async move {
        let host = headers["host"].to_str().unwrap().to_string();
        Redirect::temporary(&format!("http://api.{host}/there"))
    };
    let routes = Router::new()
        .route("/hop", get(hop))
        .route("/there", get(|| async { "arrived" }));
    let outside = outside(routes).await;

    let response = outside.ask("alpha", "/hop", &[]).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(text(response).await, "arrived");
}
