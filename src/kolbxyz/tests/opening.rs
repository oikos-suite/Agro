//! What a client asks for as it opens: several documents at once, before it knows its own name.

use super::*;

impl Server {
    /// The whole answer to `body`, asked by `who`.
    async fn answers(&self, who: &str, body: Value) -> Value {
        let token = self.db.mint_device_token(who, "phone").unwrap();
        let request = client().post(format!("{}/graphql", self.url));
        let request = request.bearer_auth(token).json(&body);
        request.send().await.unwrap().json().await.unwrap()
    }
}

#[tokio::test]
async fn everything_is_answered_in_one_go() {
    let server = server().await;
    server.linked("alpha");
    let answers = server
        .answers(
            "alpha",
            json!([
                { "query": "{ me { username } activeNodes { deviceId } playbackHandoff { deviceId } }" },
                { "query": "{ nothingOfTheSort }" },
                { "query": "query Mine($who: [String!]) { looks(usernames: $who) { username } kolbxyzSignIn { account } }" },
            ]),
        )
        .await;
    assert_eq!(answers[0]["data"]["me"]["username"], "alpha");
    assert_eq!(answers[0]["data"]["activeNodes"], json!([]));
    assert!(
        answers[1]["errors"][0]["message"].is_string(),
        "one that is refused leaves the others alone: {answers}"
    );
    let last = &answers[2]["data"];
    assert_eq!(last["looks"], json!([{ "username": "alpha" }]));
    let config = server.browser().get("/api/v1/kolbxyz/config").await.1;
    assert_eq!(last["kolbxyzSignIn"]["account"], config["account"]);
}

#[tokio::test]
async fn nobody_named_means_the_people_around() {
    let server = server().await;
    for who in ["gamma", "delta"] {
        server
            .db
            .create_account(who, PASSPHRASE, Role::Member, AccountState::Active)
            .unwrap();
    }
    for who in ["alpha", "beta", "gamma", "delta"] {
        server.linked(who);
        server.db.set_discoverable(who, true).unwrap();
    }
    server.tick().await.unwrap();
    server.db.send_friend_request("beta", "alpha").unwrap();
    server.db.accept_friend_request("alpha", "beta").unwrap();
    server.db.send_friend_request("gamma", "alpha").unwrap();
    let mut around: Vec<String> = server
        .asks("alpha", "{ it: looks { username } }")
        .await
        .as_array()
        .unwrap()
        .iter()
        .map(|person| person["username"].as_str().unwrap().to_string())
        .collect();
    around.sort();
    assert_eq!(around, ["alpha", "beta", "gamma"]);
}

#[tokio::test]
async fn a_request_carries_only_so_many() {
    let server = server().await;
    server.linked("alpha");
    let many = vec![json!({ "query": "{ me { username } }" }); 9];
    let answer = server.answers("alpha", json!(many)).await;
    let said = answer["errors"][0]["message"].as_str().unwrap();
    assert!(said.contains("At most 8"), "{answer}");
}
