//! Answers read from part of a history are still about all of it.

use super::*;

fn field<'a>(data: &'a serde_json::Value, path: &str) -> &'a serde_json::Value {
    data.pointer(path)
        .unwrap_or_else(|| panic!("no {path} in {data}"))
}

/// The year list asks for the first play alone, which is looked up rather than counted.
#[tokio::test]
async fn the_first_play_is_the_same_alone_and_beside_the_rest() {
    let h = harness();
    h.seed_plays("alpha", "Xtal", "Aphex Twin", 3, 800 * 86_400);
    h.seed_plays("alpha", "Ptolemy", "Aphex Twin", 3, 3600);

    let mut answers = Vec::new();
    for fields in ["firstPlayedAt", "firstPlayedAt playsTotal"] {
        let query = format!(r#"{{ listeningStats(userId: "alpha") {{ {fields} }} }}"#);
        let response = h.run_as(&h.alpha, &query).await;
        assert_allowed(&response, fields);
        let data = response.data.into_json().unwrap();
        answers.push(field(&data, "/listeningStats/firstPlayedAt").clone());
    }
    assert!(answers[0].is_i64(), "{answers:?}");
    assert_eq!(answers[0], answers[1]);

    // Narrowed to a device that has no plays, there is no first one.
    let query = r#"{ listeningStats(userId: "alpha", deviceName: "other") { firstPlayedAt } }"#;
    let data = h.run_as(&h.alpha, query).await.data.into_json().unwrap();
    assert!(field(&data, "/listeningStats/firstPlayedAt").is_null());
}

/// A recap loads its own year, and still knows who was played before it.
#[tokio::test]
async fn a_recap_knows_the_years_before_it() {
    use chrono::Datelike;
    let h = harness();
    h.seed_plays("alpha", "Xtal", "Aphex Twin", 3, 800 * 86_400);
    h.seed_plays("alpha", "Xtal", "Aphex Twin", 3, 60);
    h.seed_plays("alpha", "Neon", "Justice", 2, 60);

    let now = chrono::Utc::now();
    let year = (now - chrono::Duration::seconds(60)).year();
    let query = format!(
        r#"{{ agroWrapped(userId: "alpha", year: {year}) {{
            totalPlays newArtistsCount trackHighlights {{ title discovered }} }} }}"#
    );
    let response = h.run_as(&h.alpha, &query).await;
    assert_allowed(&response, "a recap");
    let data = response.data.into_json().unwrap();
    let recap = field(&data, "/agroWrapped");
    assert_eq!(recap["totalPlays"], 5);
    assert_eq!(recap["newArtistsCount"], 1, "only Justice is new");
    assert_eq!(recap["trackHighlights"][0]["title"], "Xtal");
    let discovered = recap["trackHighlights"][0]["discovered"].as_str().unwrap();
    let then = (now - chrono::Duration::days(800)).year().to_string();
    assert!(discovered.starts_with(&then), "{discovered}");
}

/// Two listeners share what they play most, however long ago they played it.
#[tokio::test]
async fn a_taste_match_reads_both_whole_histories() {
    let h = harness();
    h.befriend("alpha", "beta");
    h.db.set_visibility("beta", false, true).unwrap();
    h.seed_plays("alpha", "Xtal", "Aphex Twin", 4, 800 * 86_400);
    h.seed_plays("beta", "Xtal", "Aphex Twin", 2, 3600);
    h.seed_plays("beta", "Neon", "Justice", 1, 3600);

    let query = r#"{ tasteMatch(username: "beta") { score sharedTracks { name value } } }"#;
    let response = h.run_as(&h.alpha, query).await;
    assert_allowed(&response, "a taste match");
    let data = response.data.into_json().unwrap();
    assert_eq!(field(&data, "/tasteMatch/score"), 100);
    assert_eq!(field(&data, "/tasteMatch/sharedTracks/0/value"), 4);
}
