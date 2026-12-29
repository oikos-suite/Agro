//! A stand-in for the kolbxyz account, that answers what the real one is agreed to answer.

use crate::lock::LockExt;
use answers::{changes, finish, person, sign_out, speak, user};
use axum::routing::{get, post, put};
use axum::Router;
use friends::{between, Between};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

mod answers;
mod friends;

pub(super) const KEY: &str = "the-key-of-agro";

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Stands {
    Fine,
    /// `until`, in milliseconds like every time over there.
    Suspended(Option<i64>),
    Deleted,
    Unheard,
}

/// How someone comes in: with their passkey just now, or not quite.
#[derive(Clone, Copy)]
pub(super) struct SignsIn {
    pub(super) seconds_ago: i64,
    pub(super) recovered: bool,
}

pub(super) const NOW: SignsIn = SignsIn {
    seconds_ago: 0,
    recovered: false,
};

struct Code {
    challenge: String,
    who: String,
    how: SignsIn,
}

struct Someone {
    name: String,
    animal: String,
    language: Option<String>,
    stands: Stands,
}

impl Someone {
    fn as_user(&self, id: &str) -> Value {
        json!({
            "id": id,
            "username": self.name,
            "picture": format!("https://account.example/pics/a-{}.webp", self.animal),
            "look": {
                "animal": self.animal, "coat": 1, "scarf": 4, "hat": "crown",
                "planet": "lavender", "colour": "#e7defc",
            },
            "language": self.language,
        })
    }
}

#[derive(Default)]
struct World {
    people: HashMap<String, Someone>,
    codes: HashMap<String, Code>,
    /// Whose each token is. By its hash, as the real one keeps them.
    tokens: HashMap<String, String>,
    changes: Vec<String>,
    everyone: bool,
    down: bool,
    between: Between,
}

#[derive(Clone)]
pub(super) struct FakeAccount {
    pub(super) url: String,
    world: Arc<Mutex<World>>,
}

impl FakeAccount {
    pub(super) async fn start() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let account = Self {
            url: format!("http://{}", listener.local_addr().unwrap()),
            world: Arc::default(),
        };
        let app = Router::new()
            .route("/v1/connect/finish", post(finish))
            .route("/v1/apps/agro/user", get(user))
            .route("/v1/apps/agro/signout", post(sign_out))
            .route("/v1/apps/agro/changes", get(changes))
            .route("/v1/apps/agro/people/{id}", get(person))
            .route("/v1/apps/agro/people/{id}/friends", post(between))
            .route("/v1/apps/agro/people/{id}/language", put(speak))
            .with_state(account.clone());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        account
    }

    /// Registers a person, as `p-<name>`.
    pub(super) fn knows(&self, name: &str) -> String {
        let id = format!("p-{}", name.to_lowercase());
        let mut world = self.world.lock_recover();
        let someone = Someone {
            name: name.into(),
            animal: "fox".into(),
            language: None,
            stands: Stands::Fine,
        };
        world.people.insert(id.clone(), someone);
        id
    }

    /// Changes how a person stands and announces it, as an administrator over there does.
    pub(super) fn now_stands(&self, id: &str, stands: Stands) {
        let mut world = self.world.lock_recover();
        world.people.get_mut(id).unwrap().stands = stands;
        world.changes.push(id.into());
    }

    /// The same with nothing to announce it: what a copy put back, or an end that came, is like.
    pub(super) fn changes_silently(&self, id: &str, stands: Stands) {
        let mut world = self.world.lock_recover();
        world.people.get_mut(id).unwrap().stands = stands;
    }

    pub(super) fn renames(&self, id: &str, name: &str) {
        let mut world = self.world.lock_recover();
        world.people.get_mut(id).unwrap().name = name.into();
        world.changes.push(id.into());
    }

    /// The person takes another animal.
    pub(super) fn becomes(&self, id: &str, animal: &str) {
        let mut world = self.world.lock_recover();
        world.people.get_mut(id).unwrap().animal = animal.into();
        world.changes.push(id.into());
    }

    /// The person chooses a language, on their account's page or in another service.
    pub(super) fn speaks(&self, id: &str, language: &str) {
        let mut world = self.world.lock_recover();
        world.people.get_mut(id).unwrap().language = Some(language.into());
        world.changes.push(id.into());
    }

    pub(super) fn language_of(&self, id: &str) -> Option<String> {
        self.world.lock_recover().people[id].language.clone()
    }

    /// The person signs every app out, from their own security page.
    pub(super) fn signs_out_everywhere(&self, id: &str) {
        let mut world = self.world.lock_recover();
        world.tokens.retain(|_, who| who != id);
        world.changes.push(id.into());
    }

    pub(super) fn is_down(&self, down: bool) {
        self.world.lock_recover().down = down;
    }

    pub(super) fn lost_track(&self) {
        self.world.lock_recover().everyone = true;
    }

    pub(super) fn open_sign_ins(&self) -> usize {
        self.world.lock_recover().tokens.len()
    }

    /// What its page does once a person has said yes: returns the address the browser goes to.
    pub(super) fn says_yes(&self, address: &str, who: &str, how: SignsIn) -> String {
        let asked = asked(address, &self.url);
        assert_eq!(asked["app"], "agro");
        assert!(asked["redirect"].ends_with("/api/v1/kolbxyz/callback"));
        let code = format!("code-{}", uuid::Uuid::new_v4());
        self.world.lock_recover().codes.insert(
            code.clone(),
            Code {
                challenge: asked["challenge"].clone(),
                who: who.into(),
                how,
            },
        );
        format!(
            "{}?kolbxyz_code={code}&kolbxyz_state={}",
            asked["redirect"], asked["state"]
        )
    }

    pub(super) fn says_no(&self, address: &str) -> String {
        let asked = asked(address, &self.url);
        format!(
            "{}?kolbxyz_error=cancelled&kolbxyz_state={}",
            asked["redirect"], asked["state"]
        )
    }
}

/// What an address of its `/connect` page asks for.
pub(super) fn asked(address: &str, account: &str) -> HashMap<String, String> {
    let url = reqwest::Url::parse(address).unwrap();
    assert!(
        address.starts_with(&format!("{account}/connect?")),
        "{address}"
    );
    url.query_pairs().into_owned().collect()
}
