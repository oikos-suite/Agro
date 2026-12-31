//! What a server that signs in with kolbxyz says about the people behind its usernames.

use super::*;
use crate::db::kolbxyz::Person;

/// `beta` and `stranger` have a kolbxyz account; `alpha` has not brought theirs yet.
fn harness_with_people() -> Harness {
    let h = harness();
    for (username, name) in [("beta", "Bea"), ("stranger", "Stan")] {
        let person = Person::for_tests(&format!("p-{username}"), name);
        h.db.link_kolbxyz(username, &person).unwrap();
    }
    h
}

async fn names_seen_by(h: &Harness, account: &Account) -> String {
    let query =
        r#"{ looks(usernames: ["alpha", "Beta", "stranger", "nobody"]) { username name } }"#;
    let r = h.run_as(account, query).await;
    assert_allowed(&r, "looks");
    r.data.to_string()
}

/// The same rule as `profile`: a name asked about must not be a way to find out who is here.
#[tokio::test]
async fn a_look_is_given_to_whoever_may_see_the_profile() {
    let h = harness_with_people();
    let (beta, stranger) = (
        r#"{username: "beta", name: "Bea"}"#,
        r#"{username: "stranger", name: "Stan"}"#,
    );
    let seen = names_seen_by(&h, &h.beta).await;
    assert_eq!(seen, format!("{{looks: [{beta}, {stranger}]}}"));

    h.db.set_discoverable("stranger", false).unwrap();
    let seen = names_seen_by(&h, &h.beta).await;
    assert_eq!(seen, format!("{{looks: [{beta}]}}"));
    let seen = names_seen_by(&h, &h.stranger).await;
    assert_eq!(
        seen,
        format!("{{looks: [{beta}, {stranger}]}}"),
        "not even their own"
    );

    h.befriend("beta", "stranger");
    let seen = names_seen_by(&h, &h.beta).await;
    assert_eq!(seen, format!("{{looks: [{beta}, {stranger}]}}"));

    h.db.block_user("stranger", "beta").unwrap();
    let seen = names_seen_by(&h, &h.beta).await;
    assert_eq!(seen, format!("{{looks: [{beta}]}}"));

    let seen = names_seen_by(&h, &h.alpha).await;
    assert_eq!(
        seen,
        format!("{{looks: [{beta}, {stranger}]}}"),
        "an administrator has everybody to look after"
    );
}

#[tokio::test]
async fn a_look_says_how_to_draw_someone() {
    let h = harness_with_people();
    let query = r#"{ looks(usernames: ["beta"]) { animal coat planet colour picture } }"#;
    let r = h.run_as(&h.beta, query).await;
    assert_eq!(
        r.data.to_string(),
        r##"{looks: [{animal: "fox", coat: 0, planet: "meadow", colour: "#cdeefa", picture: "https://account.example/pics/a-fox.webp"}]}"##
    );
}

#[tokio::test]
async fn looks_are_not_asked_for_by_the_thousand() {
    let h = harness_with_people();
    let names = vec![r#""beta""#; 201].join(",");
    let r = h
        .run_as(
            &h.beta,
            &format!("{{ looks(usernames: [{names}]) {{ name }} }}"),
        )
        .await;
    assert_refused(&r, "201 names at once");
}

/// One account, so one place to change a name. The rest of the profile is Agro's.
#[tokio::test]
async fn the_name_and_the_picture_are_changed_at_the_kolbxyz_account() {
    let h = harness_with_people();
    let update =
        |fields: &str| format!("mutation {{ updateProfile({fields}) {{ displayName bio }} }}");
    for fields in [
        r#"displayName: "Somebody else""#,
        r#"avatarUrl: "https://elsewhere/pic""#,
    ] {
        let r = h.run_as(&h.beta, &update(fields)).await;
        assert_refused(&r, fields);
    }
    // Wanda sends back all it was given, to change one thing.
    let same =
        r#"displayName: "Bea", avatarUrl: "https://account.example/pics/a-fox.webp", bio: "Hi""#;
    let r = h.run_as(&h.beta, &update(same)).await;
    assert_eq!(
        r.data.to_string(),
        r#"{updateProfile: {displayName: "Bea", bio: "Hi"}}"#
    );
    let r = h.run_as(&h.alpha, &update(r#"displayName: "Al""#)).await;
    assert_allowed(&r, "an account that has no other name");
}
