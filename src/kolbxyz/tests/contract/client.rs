//! The client asks in the words agreed, and makes of each answer what it says.

use super::*;
use crate::lock::LockExt;
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use std::sync::Mutex;

/// Gives the answer of one example to whoever asks for it in its words.
async fn agreed(State(now): State<Arc<Mutex<Example>>>, request: Request) -> Response {
    let Example { name, ask, answer } = now.lock_recover().clone();
    let (head, body) = request.into_parts();
    assert_eq!(head.method.as_str(), ask.method, "{name}");
    assert_eq!(head.uri.to_string(), ask.path, "{name}");
    let shown = head.headers[header::AUTHORIZATION].to_str().unwrap();
    assert_eq!(shown, format!("Bearer {}", ask.shows), "{name}");
    let body = axum::body::to_bytes(body, 10_000).await.unwrap();
    let body = (!body.is_empty()).then(|| serde_json::from_slice::<Value>(&body).unwrap());
    assert_eq!(body, ask.body, "{name}");
    let status = StatusCode::from_u16(answer.status).unwrap();
    (status, Json(answer.body)).into_response()
}

/// Asks this as the rest of the server would, and says what came of it.
async fn asks(url: &str, ask: &Ask) -> Result<String, No> {
    let account = Account::new(&Config {
        account: url.into(),
        app: "agro".into(),
        key: ask.shows.clone(),
        home: "https://agro.example".into(),
        link_days: None,
        newcomers: None,
        sealer: Sealer::new("a-key-for-these-tests-only").unwrap(),
    })
    .unwrap();
    let said = |key: &str| ask.body.as_ref().unwrap()[key].as_str().unwrap();
    let parts: Vec<&str> = ask.path.trim_start_matches("/v1/").split('/').collect();
    Ok(match (ask.method.as_str(), &parts[..]) {
        ("POST", ["connect", "finish"]) => {
            let finished = account
                .finish(said("code"), said("verifier"), said("device"))
                .await?;
            let (who, how) = (finished.user, finished.sign_in);
            assert!(who.picture.is_some_and(|p| p.starts_with("https://")));
            assert!(who.look.colour.starts_with('#'));
            format!(
                "{} is {}, {} on {}, recovered {}, {}",
                who.id,
                who.username,
                who.look.animal,
                who.look.planet,
                how.recovered,
                finished.token
            )
        }
        ("GET", ["apps", "agro", "user"]) => {
            account.sign_in_stands(&ask.shows).await?;
            "stands".into()
        }
        ("POST", ["apps", "agro", "signout"]) => {
            account.sign_out(&ask.shows).await?;
            "ended".into()
        }
        ("GET", ["apps", "agro", "people", id]) => {
            let (who, friends) = account.person(id).await?;
            format!(
                "{} speaks {:?}, {}",
                who.username,
                who.language,
                lists(friends.unwrap())
            )
        }
        ("POST", ["apps", "agro", "people", id, "friends"]) => {
            lists(account.friend_act(id, ask.body.as_ref().unwrap()).await?)
        }
        ("PUT", ["apps", "agro", "people", id, "language"]) => {
            account.speak(id, said("language")).await?;
            "taken".into()
        }
        ("GET", ["apps", "agro", changes]) if changes.starts_with("changes") => {
            let heard = account
                .changes(changes.strip_prefix("changes?since="))
                .await?;
            let who: Vec<String> = heard.changes.into_iter().map(|c| c.user).collect();
            format!(
                "[{}] then {}, everyone {}, friends {}",
                who.join(","),
                heard.next,
                heard.everyone,
                heard.friends
            )
        }
        other => panic!("this server never asks {other:?}"),
    })
}

fn lists(of: crate::db::kolbxyz::Friends) -> String {
    [of.friends, of.asked, of.asking, of.blocked]
        .map(|ids| ids.join(","))
        .join("/")
}

/// What is made of each. An example that is not here fails too: nobody has read it yet.
fn understood(name: &str) -> &'static str {
    match name {
        "where to start" => "[] then 0, everyone false, friends true",
        "Ann signs in" => "p-ann is Ann, fox on lavender, recovered false, token-of-ann",
        "Zoe signs in with Wanda" => "p-zoe is Zoe, panda on autumn, recovered false, token-of-zoe",
        "a code used twice" => "StartAgain",
        "a sign-in that stands" => "stands",
        "somebody" => "Ann speaks None, ///",
        "somebody it never heard of" => "Unknown",
        "with a key that is not its own" => "Setup(\"it answered 401 Unauthorized wrong_key\")",
        "Ann speaks French" => "taken",
        "a language nobody has" => "Setup(\"it answered 400 Bad Request bad_request\")",
        "what changed since" => "[p-ann] then 1, everyone false, friends true",
        "from a time the account does not know" => "[] then 1, everyone true, friends true",
        "Ann asks Zoe" => "//p-zoe/",
        "Zoe says yes" | "Zoe says yes twice" => "p-ann///",
        "friends since before" => "p-zoe///",
        "Ann blocks Zoe" => "///p-zoe",
        "Ann ends it" | "Ann lets Zoe back" => "///",
        "nobody is asking any more" => "Refused no_request",
        "Ann asks whoever she blocked" => "Refused you_blocked_them",
        "suspended for an hour" => "Suspended { until: Some(1798768801) }",
        "suspended for good" | "a sign-in of somebody suspended" => "Suspended { until: None }",
        "Zoe signs out" => "ended",
        "a sign-in that has ended" => "SignedOut",
        "an account that was deleted" => "Deleted",
        _ => panic!("a new example, {name:?}: say here what this server makes of it"),
    }
}

#[tokio::test]
async fn it_asks_as_agreed_and_understands_every_answer() {
    let examples = examples();
    let now = Arc::new(Mutex::new(examples[0].clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new().fallback(agreed).with_state(now.clone());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    for example in examples {
        *now.lock_recover() = example.clone();
        let made_of_it = match asks(&url, &example.ask).await {
            Ok(what) => what,
            Err(No::Refused { code, message }) => {
                assert!(!message.is_empty(), "{}", example.name);
                format!("Refused {code}")
            }
            Err(no) => format!("{no:?}"),
        };
        assert_eq!(made_of_it, understood(&example.name), "{}", example.name);
    }
}
