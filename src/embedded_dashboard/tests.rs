use super::*;
use std::io::Read;

/// One request, and what came back: the status, the headers and the body.
async fn ask(path: &str, headers: &[(header::HeaderName, &str)]) -> (StatusCode, HeaderMap, Bytes) {
    let mut asked = HeaderMap::new();
    for (name, value) in headers {
        asked.insert(name.clone(), HeaderValue::from_str(value).unwrap());
    }
    let response = static_dashboard_handler(path.parse().unwrap(), asked).await;
    let (parts, body) = response.into_parts();
    let body = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    (parts.status, parts.headers, body)
}

/// The dashboard's script, whose name changes with its content.
fn script() -> String {
    DashboardAssets::iter()
        .find(|path| path.starts_with("assets/index") && path.ends_with(".js"))
        .map(|path| format!("/{path}"))
        .expect("build the dashboard first: npm --prefix dashboard run build")
}

#[tokio::test]
async fn a_script_is_kept_for_good_and_the_page_is_asked_about() {
    let (status, headers, _) = ask(&script(), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers[header::CACHE_CONTROL],
        "public, max-age=31536000, immutable"
    );
    for path in ["/", "/index.html", "/settings", "/agro-logo.png"] {
        let (status, headers, _) = ask(path, &[]).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(headers[header::CACHE_CONTROL], "no-cache", "{path}");
    }
}

#[tokio::test]
async fn what_a_browser_holds_is_not_sent_again() {
    let (_, headers, _) = ask("/", &[]).await;
    let tag = headers[header::ETAG].to_str().unwrap().to_string();
    let several = format!("\"old\", W/{tag}");
    for held in [tag.as_str(), several.as_str()] {
        let (status, again, body) = ask("/", &[(header::IF_NONE_MATCH, held)]).await;
        assert_eq!(status, StatusCode::NOT_MODIFIED);
        assert_eq!(again[header::ETAG], tag.as_str());
        assert!(body.is_empty());
    }
    let (status, ..) = ask("/", &[(header::IF_NONE_MATCH, "\"old\"")]).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_script_travels_smaller_to_whoever_takes_it() {
    let (_, plain, whole) = ask(&script(), &[]).await;
    assert!(!plain.contains_key(header::CONTENT_ENCODING));
    let (_, headers, small) = ask(&script(), &[(header::ACCEPT_ENCODING, "br, gzip")]).await;
    assert_eq!(headers[header::CONTENT_ENCODING], "gzip");
    assert_eq!(headers[header::VARY], "Accept-Encoding");
    assert!(small.len() * 2 < whole.len());
    let mut back = Vec::new();
    flate2::read::GzDecoder::new(&small[..])
        .read_to_end(&mut back)
        .unwrap();
    assert_eq!(back, whole);

    let (_, refused, _) = ask(&script(), &[(header::ACCEPT_ENCODING, "gzip;q=0")]).await;
    assert!(!refused.contains_key(header::CONTENT_ENCODING));
    // A picture is as small as it gets.
    let (_, picture, _) = ask("/agro-logo.png", &[(header::ACCEPT_ENCODING, "gzip")]).await;
    assert!(!picture.contains_key(header::CONTENT_ENCODING));
}

#[tokio::test]
async fn a_script_from_before_an_update_is_gone_and_not_a_page() {
    for path in ["/assets/index-old.js", "/friends/dance-dodo-0.avif"] {
        assert_eq!(ask(path, &[]).await.0, StatusCode::NOT_FOUND, "{path}");
    }
}
