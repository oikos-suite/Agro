//! The stand-in the other tests talk to answers what the real account does.

use super::*;
use sha2::{Digest, Sha256};

/// What the file calls something, and what it is here: a code or a token made at random.
type Names = Vec<(String, String)>;

fn renamed(text: &str, names: &Names, back: bool) -> String {
    names
        .iter()
        .fold(text.into(), |text: String, (name, real)| match back {
            false => text.replace(name, real),
            true => text.replace(real, name),
        })
}

/// Leaves of an answer that are not the same on both sides, by what kind of thing they are.
const DIFFER: [&str; 5] = ["message", "picture", "look", "at", "accountCreated"];

fn kinds(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            for (key, field) in fields {
                if DIFFER.contains(&key.as_str()) {
                    kind(field);
                } else {
                    kinds(field);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(kinds),
        _ => {}
    }
}

fn kind(value: &mut Value) {
    match value {
        Value::Object(fields) => fields.values_mut().for_each(kind),
        Value::Array(items) => items.iter_mut().for_each(kind),
        Value::Null => {}
        Value::Bool(_) => *value = json!("a yes or no"),
        Value::Number(_) => *value = json!("a number"),
        Value::String(_) => *value = json!("a text"),
    }
}

/// Somebody says yes on the account's page, and a code comes back for this server.
fn code_of(account: &FakeAccount, who: &str, verifier: &str) -> String {
    let challenge = crate::oidc::base64url(&Sha256::digest(verifier.as_bytes()));
    let back = account.says_yes(
        &format!(
            "{}/connect?app=agro&challenge={challenge}&state=s\
             &redirect=https://agro.example/api/v1/kolbxyz/callback",
            account.url
        ),
        who,
        NOW,
    );
    let (_, code) = back.split_once("kolbxyz_code=").unwrap();
    code.split_once('&').unwrap().0.into()
}

#[tokio::test]
async fn it_answers_as_the_real_one() {
    let account = FakeAccount::start().await;
    let (ann, zoe) = (account.knows("Ann"), account.knows("Zoe"));
    let http = reqwest::Client::new();
    let mut names = Names::new();
    for Example { name, ask, answer } in examples() {
        let said = |key: &str| ask.body.as_ref().unwrap()[key].as_str().unwrap();
        match name.as_str() {
            "Ann signs in" => names.push((
                said("code").into(),
                code_of(&account, &ann, said("verifier")),
            )),
            "Zoe signs in with Wanda" => {
                names.push((
                    said("code").into(),
                    code_of(&account, &zoe, said("verifier")),
                ));
            }
            "suspended for an hour" => {
                account.now_stands(&ann, Stands::Suspended(answer.body["until"].as_i64()));
            }
            "suspended for good" => account.now_stands(&ann, Stands::Suspended(None)),
            "an account that was deleted" => account.now_stands(&zoe, Stands::Deleted),
            _ => {}
        }
        let method = Method::from_bytes(ask.method.as_bytes()).unwrap();
        let mut request = http
            .request(method, format!("{}{}", account.url, ask.path))
            .bearer_auth(renamed(&ask.shows, &names, false));
        if let Some(body) = &ask.body {
            let body = renamed(&body.to_string(), &names, false);
            request = request.json(&serde_json::from_str::<Value>(&body).unwrap());
        }
        let response = request.send().await.unwrap();
        let status = response.status().as_u16();
        let text = response.text().await.unwrap();
        let mut body: Value = serde_json::from_str(&text).unwrap();
        if let (Some(real), Some(agreed)) = (body["token"].as_str(), answer.body["token"].as_str())
        {
            names.push((agreed.into(), real.into()));
            body = serde_json::from_str(&renamed(&text, &names, true)).unwrap();
        }
        let mut agreed = answer;
        kinds(&mut agreed.body);
        kinds(&mut body);
        assert_eq!(Answer { status, body }, agreed, "{name}");
    }
}
