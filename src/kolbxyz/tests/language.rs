//! The language is the kolbxyz account's: chosen here or elsewhere, it is the same.

use super::*;

impl Server {
    async fn language_of(&self, who: &str) -> Value {
        let query = "{ it: kolbxyzSignIn { language } }";
        self.asks(who, query).await["language"].clone()
    }

    async fn chooses(&self, who: &str, language: &str) -> Value {
        let mutation = format!(r#"mutation {{ it: chooseLanguage(language: "{language}") }}"#);
        self.asks(who, &mutation).await
    }
}

#[tokio::test]
async fn a_language_chosen_elsewhere_is_heard_here() {
    let server = server().await;
    let who = server.linked("beta");
    server.tick().await.unwrap();
    assert_eq!(server.language_of("beta").await, Value::Null);
    server.account.speaks(&who, "fr");
    server.tick().await.unwrap();
    assert_eq!(server.language_of("beta").await, json!("fr"));
}

#[tokio::test]
async fn a_language_chosen_here_is_the_accounts_at_once() {
    let server = server().await;
    let who = server.linked("beta");
    assert_eq!(server.chooses("beta", "fr").await, json!(true));
    assert_eq!(server.account.language_of(&who).as_deref(), Some("fr"));
    assert_eq!(server.language_of("beta").await, json!("fr"));
    // Hearing of it afterwards changes nothing.
    server.tick().await.unwrap();
    assert_eq!(server.language_of("beta").await, json!("fr"));
}

#[tokio::test]
async fn whoever_signs_in_brings_their_language_along() {
    let server = server().await;
    let who = server.account.knows("Zoe");
    server.account.speaks(&who, "fr");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let (_, step) = browser.post("/api/v1/kolbxyz/create", json!({})).await;
    assert_eq!(step["step"], "ready");
    assert_eq!(server.language_of("zoe").await, json!("fr"));
}

#[tokio::test]
async fn a_choice_no_account_takes_is_left_to_the_device() {
    let server = server().await;
    assert_eq!(server.chooses("alpha", "fr").await, json!(false));
    server.linked("beta");
    assert_eq!(server.chooses("beta", "tlh").await, json!(false));
    assert_eq!(server.language_of("beta").await, Value::Null);
}

#[tokio::test]
async fn nothing_changes_when_the_account_does_not_answer() {
    let server = server().await;
    let who = server.linked("beta");
    server.account.speaks(&who, "en");
    server.tick().await.unwrap();
    server.account.is_down(true);
    let refusal = server.chooses("beta", "fr").await;
    assert!(refusal.as_str().unwrap().contains("nothing has changed"));
    assert_eq!(server.language_of("beta").await, json!("en"));
}

#[tokio::test]
async fn the_page_to_sign_in_on_opens_in_the_language_one_was_reading() {
    let server = server().await;
    let mut browser = server.browser();
    let to = browser.follow("/api/v1/kolbxyz/start?lang=fr").await;
    assert!(to.ends_with("&lang=fr"), "{to}");
    // Whatever is not the code of a language is left out, not passed on.
    let to = browser
        .follow("/api/v1/kolbxyz/start?lang=fr%26fresh%3D1")
        .await;
    assert!(!to.contains("lang") && !to.contains("fresh"), "{to}");
}
