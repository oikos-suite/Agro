//! Talking to the kolbxyz account: who someone is, and whether that still stands.

use super::*;
use crate::db::kolbxyz::{Friends, Person};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

const TIMEOUT: Duration = Duration::from_secs(10);

pub(super) struct Account {
    http: reqwest::Client,
    url: String,
    app: String,
    key: String,
}

/// Why the kolbxyz account did not simply say yes.
///
/// The first four are about the person and change what they may do here. The others say nothing
/// about anybody, and must never sign anyone out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum No {
    SignedOut,
    /// `until`, in seconds since 1970, when it ends by itself.
    Suspended {
        until: Option<i64>,
    },
    Deleted,
    Unknown,
    /// The code was used, too old, or not for this verifier.
    StartAgain,
    /// What they asked for about somebody else cannot be. `message` is for people to read.
    Refused {
        code: String,
        message: String,
    },
    /// The kolbxyz account does not accept this server's key or name: the operator's to fix.
    Setup(String),
    /// Down, overloaded, or not making sense.
    Away(String),
}

/// How the person came in over there.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct SignIn {
    /// When they last used their passkey, in milliseconds since 1970.
    pub(super) at: i64,
    /// They used the recovery code, or a passkey added with it in the last three days: whoever has
    /// found somebody's code looks exactly like this.
    pub(super) recovered: bool,
}

impl SignIn {
    /// Until when this counts as proof that the person themselves is here, if it does at all.
    pub(super) fn proved_until(self) -> Option<i64> {
        let until = self.at / 1000 + PROVED_SECS;
        (!self.recovered && until > chrono::Utc::now().timestamp()).then_some(until)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Finished {
    pub(super) user: Person,
    pub(super) sign_in: SignIn,
    /// Asks later whether this sign-in still stands. Kept off every page.
    pub(super) token: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Changes {
    #[serde(default)]
    pub(super) changes: Vec<Change>,
    pub(super) next: Cursor,
    /// This server missed some, so everyone is to be asked about.
    #[serde(default)]
    pub(super) everyone: bool,
    /// The account keeps this server's friends. An older one does not.
    #[serde(default)]
    pub(super) friends: bool,
}

#[derive(Debug, Deserialize)]
pub(super) struct Change {
    pub(super) user: String,
}

/// Where to go on from. Whatever it is made of is the kolbxyz account's business.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum Cursor {
    Number(i64),
    Text(String),
}

impl std::fmt::Display for Cursor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cursor::Number(n) => write!(f, "{n}"),
            Cursor::Text(text) => f.write_str(text),
        }
    }
}

#[derive(Deserialize)]
struct Whose {
    user: Person,
    friends: Option<Friends>,
}

#[derive(Deserialize)]
struct Refusal {
    error: RefusalBody,
    /// When it stops being so, in milliseconds since 1970 like every time over there.
    until: Option<i64>,
}

#[derive(Deserialize)]
struct RefusalBody {
    code: String,
    #[serde(default)]
    message: String,
}

impl Account {
    pub(super) fn new(config: &Config) -> reqwest::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(TIMEOUT)
                // It has no reason to send this server elsewhere, and the key goes with each request.
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            url: config.account.clone(),
            app: config.app.clone(),
            key: config.key.clone(),
        })
    }

    /// Trades a code that came back with a browser for the person who was in front of it.
    pub(super) async fn finish(
        &self,
        code: &str,
        verifier: &str,
        device: &str,
    ) -> Result<Finished, No> {
        let request = self
            .http
            .post(format!("{}/v1/connect/finish", self.url))
            .bearer_auth(&self.key)
            .json(&json!({
                "app": self.app,
                "code": code,
                "verifier": verifier,
                "device": device,
            }));
        answer(request).await
    }

    fn person_url(&self, id: &str) -> String {
        let id = urlencoding::encode(id);
        format!("{}/v1/apps/{}/people/{id}", self.url, self.app)
    }

    /// How a person stands, whether or not any sign-in of theirs is left, and their friends where
    /// the account keeps them.
    pub(super) async fn person(&self, id: &str) -> Result<(Person, Option<Friends>), No> {
        let request = self.http.get(self.person_url(id)).bearer_auth(&self.key);
        let whose: Whose = answer(request).await?;
        Ok((whose.user, whose.friends))
    }

    /// Does what a person does here about somebody else, and answers their friends as they are now.
    pub(super) async fn friend_act(&self, id: &str, what: &Value) -> Result<Friends, No> {
        #[derive(Deserialize)]
        struct Theirs {
            friends: Friends,
        }
        let url = format!("{}/friends", self.person_url(id));
        let request = self.http.post(url).bearer_auth(&self.key).json(what);
        let theirs: Theirs = answer(request).await?;
        Ok(theirs.friends)
    }

    /// Takes the language a person chose here for every service.
    pub(super) async fn speak(&self, id: &str, language: &str) -> Result<(), No> {
        let url = format!("{}/language", self.person_url(id));
        let request = self.http.put(url).bearer_auth(&self.key);
        answer::<Value>(request.json(&json!({ "language": language }))).await?;
        Ok(())
    }

    /// Whether one sign-in still stands.
    pub(super) async fn sign_in_stands(&self, token: &str) -> Result<(), No> {
        let url = format!("{}/v1/apps/{}/user", self.url, self.app);
        let _: Whose = answer(self.http.get(url).bearer_auth(token)).await?;
        Ok(())
    }

    /// Ends one sign-in over there, because nothing here uses it any more.
    pub(super) async fn sign_out(&self, token: &str) -> Result<(), No> {
        let url = format!("{}/v1/apps/{}/signout", self.url, self.app);
        let request = self.http.post(url).bearer_auth(token).json(&json!({}));
        match answer::<Value>(request).await {
            // Suspended, deleted or signed out already: there is nothing left to end.
            Ok(_) | Err(No::SignedOut | No::Suspended { .. } | No::Deleted) => Ok(()),
            Err(no) => Err(no),
        }
    }

    /// Whose access changed since `since`, or only where to start when there is none.
    pub(super) async fn changes(&self, since: Option<&str>) -> Result<Changes, No> {
        let url = format!("{}/v1/apps/{}/changes", self.url, self.app);
        let request = self.http.get(url).bearer_auth(&self.key);
        answer(match since {
            Some(since) => request.query(&[("since", since)]),
            None => request,
        })
        .await
    }
}

async fn answer<T: DeserializeOwned>(request: reqwest::RequestBuilder) -> Result<T, No> {
    // Without the address: it can hold nothing secret, but an error is no place to find that out.
    let away = |e: reqwest::Error| No::Away(e.without_url().to_string());
    let response = request.send().await.map_err(away)?;
    let status = response.status();
    if status.is_success() {
        return response.json().await.map_err(away);
    }
    // Before reading anything into the words: a proxy in front of it answers these too.
    if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
        return Err(No::Away(format!("it answered {status}")));
    }
    let Ok(Refusal { error, until }) = response.json::<Refusal>().await else {
        return Err(No::Away(format!(
            "it answered {status} and did not say why"
        )));
    };
    Err(match (status.as_u16(), error.code.as_str()) {
        (401, "signed_out") => No::SignedOut,
        (403, "account_suspended") => No::Suspended {
            // Rounded up: asked a moment too early, it would say the same again.
            until: until.map(|ms| ms.div_euclid(1000) + 1),
        },
        (410, "account_deleted") => No::Deleted,
        (404, "no_person") => No::Unknown,
        (400, "start_again") => No::StartAgain,
        (409, _) | (404, "no_request") => No::Refused {
            code: error.code,
            message: error.message,
        },
        (_, code) => No::Setup(format!("it answered {status} {code}")),
    })
}
