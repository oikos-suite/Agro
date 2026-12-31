//! Friends are the kolbxyz account's: what is done here is done there, and the other way round.

use super::*;

/// `alpha` and `beta`, each with a kolbxyz account and a device here.
struct Two {
    server: Server,
    alpha: String,
    beta: String,
}

impl Two {
    async fn new() -> Self {
        let server = server().await;
        let (alpha, beta) = (server.linked("alpha"), server.linked("beta"));
        for who in ["alpha", "beta"] {
            server.db.set_discoverable(who, true).unwrap();
        }
        server.tick().await.unwrap();
        Two {
            server,
            alpha,
            beta,
        }
    }
}

impl Server {
    /// What `who` does here to `other`, and what they are answered.
    async fn does(&self, who: &str, mutation: &str, other: &str) -> Value {
        let ask = format!(r#"mutation {{ it: {mutation}(username: "{other}") }}"#);
        self.asks(who, &ask).await
    }

    pub(super) async fn asks(&self, who: &str, query: &str) -> Value {
        let token = self.db.mint_device_token(who, "phone").unwrap();
        let request = client().post(format!("{}/graphql", self.url));
        let request = request.bearer_auth(token).json(&json!({"query": query}));
        let answer: Value = request.send().await.unwrap().json().await.unwrap();
        match answer["errors"][0]["message"].as_str() {
            Some(error) => json!(error),
            None => answer["data"]["it"].clone(),
        }
    }

    /// Their lists here, as the stand-in writes its own: `friends / asked / asking`.
    fn friends_of(&self, who: &str) -> String {
        let names = |edges: Vec<crate::db::social::FriendEdge>| {
            let names: Vec<String> = edges.into_iter().map(|e| e.profile.username).collect();
            names.join(",")
        };
        let friends = self.db.friends(who).unwrap().into_iter();
        [
            friends.map(|p| p.username).collect::<Vec<_>>().join(","),
            names(self.db.incoming_requests(who).unwrap()),
            names(self.db.outgoing_requests(who).unwrap()),
        ]
        .join("/")
    }

    /// What the devices of `who` were told of friends, from the first message on.
    fn told(&self, who: &str) -> Vec<Value> {
        let sent = self.state.ws_hub.replay_after(0, Some(who), None).unwrap();
        let about = sent.into_iter().filter(|m| m.msg_type == "FRIEND_REQUEST");
        about.map(|m| m.payload).collect()
    }
}

#[tokio::test]
async fn asking_and_saying_yes_here_happens_over_there() {
    let Two {
        server,
        alpha,
        beta,
    } = Two::new().await;
    assert_eq!(
        server.does("beta", "sendFriendRequest", "alpha").await,
        json!(true)
    );
    assert_eq!(server.account.friends_of(&alpha), format!("/{beta}//"));
    assert_eq!(server.friends_of("alpha"), "/beta/");
    assert_eq!(server.friends_of("beta"), "//alpha");
    assert_eq!(server.told("alpha"), [json!({"from": "beta"})]);

    // Only the one who was asked can say yes.
    let own = server.does("beta", "acceptFriendRequest", "alpha").await;
    assert_eq!(own, json!(false));
    assert_eq!(server.friends_of("beta"), "//alpha");

    let yes = server.does("alpha", "acceptFriendRequest", "beta").await;
    assert_eq!(yes, json!(true));
    assert_eq!(server.account.friends_of(&beta), format!("{alpha}///"));
    assert_eq!(server.friends_of("alpha"), "beta//");
    assert_eq!(server.friends_of("beta"), "alpha//");
    assert_eq!(server.told("beta"), [json!({"accepted_by": "alpha"})]);

    // Hearing of it again, as a change like any other, says nothing twice.
    server.tick().await.unwrap();
    assert_eq!(
        (server.told("alpha").len(), server.told("beta").len()),
        (1, 1)
    );

    let done = server.does("alpha", "removeFriend", "beta").await;
    assert_eq!(done, json!(true));
    assert_eq!(server.account.friends_of(&beta), "///");
    assert_eq!(server.friends_of("beta"), "//");
}

#[tokio::test]
async fn what_happens_over_there_arrives_here() {
    let Two {
        server,
        alpha,
        beta,
    } = Two::new().await;
    server.account.does(&beta, "ask", &alpha);
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("alpha"), "/beta/");
    assert_eq!(server.told("alpha"), [json!({"from": "beta"})]);

    server.account.does(&alpha, "accept", &beta);
    server.tick().await.unwrap();
    assert!(server.db.are_friends("alpha", "beta").unwrap());
    assert_eq!(
        server.told("beta").last(),
        Some(&json!({"accepted_by": "alpha"}))
    );

    server.account.does(&beta, "remove", &alpha);
    server.tick().await.unwrap();
    assert!(!server.db.are_friends("alpha", "beta").unwrap());
    // Nobody is told who ended it: their devices only read the list again.
    assert_eq!(server.told("alpha").last(), Some(&json!({})));
}

/// Nothing is kept for later, or somebody would find a friend they had taken back since.
#[tokio::test]
async fn when_the_account_does_not_answer_nothing_has_been_done() {
    let Two { server, .. } = Two::new().await;
    server.does("beta", "sendFriendRequest", "alpha").await;
    server.account.is_down(true);
    for mutation in ["acceptFriendRequest", "removeFriend", "blockUser"] {
        let said = server.does("alpha", mutation, "beta").await;
        let said = said.as_str().unwrap_or_default();
        assert!(said.contains("nothing has changed"), "{mutation}: {said}");
        assert_eq!(server.friends_of("alpha"), "/beta/", "{mutation}");
    }
    server.account.is_down(false);
    let yes = server.does("alpha", "acceptFriendRequest", "beta").await;
    assert_eq!(yes, json!(true));
}

/// Their request waits for ever, as one does that nobody reads, and the other never sees it.
#[tokio::test]
async fn somebody_who_was_blocked_does_not_find_out() {
    let Two {
        server,
        alpha,
        beta,
    } = Two::new().await;
    server.does("alpha", "blockUser", "beta").await;
    assert_eq!(server.account.friends_of(&alpha), format!("///{beta}"));
    assert_eq!(server.told("beta"), Vec::<Value>::new());

    server.account.does(&beta, "ask", &alpha);
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("alpha"), "//");
    assert_eq!(server.told("alpha"), Vec::<Value>::new());

    // Nor by what they can do about it: it is still there to be lifted afterwards.
    server.does("beta", "removeFriend", "alpha").await;
    assert_eq!(server.account.friends_of(&alpha), format!("///{beta}"));
    server.does("alpha", "unblockUser", "beta").await;
    assert_eq!(server.account.friends_of(&alpha), "///");
    let sent = server.does("beta", "sendFriendRequest", "alpha").await;
    assert_eq!(sent, json!(true));
    assert_eq!(server.friends_of("alpha"), "/beta/");
}

/// Anybody may ask anybody over there. What comes of it here must not tell them who is here: that is
/// for each person to choose, with `discoverable`.
#[tokio::test]
async fn asking_somebody_elsewhere_does_not_reveal_that_they_are_here() {
    let Two {
        server,
        alpha,
        beta,
    } = Two::new().await;
    server.db.set_discoverable("alpha", false).unwrap();
    server.account.does(&beta, "ask", &alpha);
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("alpha"), "/beta/");

    let finds = async || {
        let ask = r#"{ it: profile(username: "alpha") { username friendState } }"#;
        let export = server.db.export_account_data("beta").unwrap();
        (
            server.asks("beta", ask).await,
            server.friends_of("beta"),
            server.told("beta"),
            export["friendships"].clone(),
        )
    };
    let nothing = (Value::Null, "//".to_string(), vec![], json!([]));
    assert_eq!(finds().await, nothing);
    // Nor does being turned down, or asking again from here.
    server.does("alpha", "removeFriend", "beta").await;
    assert_eq!(finds().await, nothing);
    let sent = server.does("beta", "sendFriendRequest", "alpha").await;
    assert_eq!((sent, finds().await), (json!(false), nothing));

    // Whoever may be found here is asked from here too, and shown as such.
    server.account.does(&beta, "ask", &alpha);
    server.tick().await.unwrap();
    server.db.set_discoverable("alpha", true).unwrap();
    let sent = server.does("beta", "sendFriendRequest", "alpha").await;
    assert_eq!(sent, json!(true));
    assert_eq!(server.friends_of("beta"), "//alpha");
}

#[tokio::test]
async fn a_code_shown_in_person_makes_friends_over_there_unless_one_blocked_the_other() {
    let Two {
        server,
        alpha,
        beta,
    } = Two::new().await;
    let redeem = async || {
        let code = server.db.create_friend_code("alpha", 5).unwrap().code;
        let ask = format!(r#"mutation {{ it: redeemFriendCode(code: "{code}") }}"#);
        server.asks("beta", &ask).await
    };
    // Said over there a moment ago, and not heard here yet.
    server.account.does(&alpha, "block", &beta);
    assert_eq!(redeem().await, Value::Null);
    assert!(!server.db.are_friends("alpha", "beta").unwrap());

    server.account.does(&alpha, "unblock", &beta);
    server.tick().await.unwrap();
    assert_eq!(redeem().await, json!("alpha"));
    assert_eq!(server.account.friends_of(&alpha), format!("{beta}///"));
    assert_eq!(
        server.told("alpha").last(),
        Some(&json!({"accepted_by": "beta"}))
    );
}

mod from_before;
