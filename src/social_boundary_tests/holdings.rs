//! What a device reports about its own files says nothing for anybody else.
//!
//! The index is shared: one row per recording, whoever holds it. That is what lets devices compare
//! their libraries, and it is why a report may only speak for the account it comes from.

use super::*;

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

impl Harness {
    async fn report(&self, who: &Account, device: &str, title: &str, local_ref: &str) {
        let query = format!(
            r#"mutation {{ reportHoldings(userId: "{}", deviceId: "{device}", tracks: [{{
                contentHash: "{HASH}", title: "{title}", artist: "Some Artist",
                durationMs: 1000, sizeBytes: 1000, localRef: "{local_ref}" }}]) }}"#,
            who.username
        );
        assert_allowed(&self.run_as(who, &query).await, "reporting a holding");
    }

    fn title(&self) -> String {
        self.db.library_track(HASH).unwrap().unwrap().title
    }

    fn refs(&self) -> Vec<(String, Option<String>)> {
        let conn = self.db.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT user_id, local_ref FROM device_holdings ORDER BY user_id")
            .unwrap();
        let rows = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        rows.map(Result::unwrap).collect()
    }
}

/// A member's report corrects the names of a file only they hold.
#[tokio::test]
pub(super) async fn a_report_refreshes_what_nobody_else_holds() {
    let h = harness();
    h.report(&h.beta, "phone", "Tipo", "1").await;
    h.report(&h.beta, "phone", "Typo", "1").await;
    assert_eq!(h.title(), "Typo");
}

/// It leaves alone the names of a file somebody else holds too.
#[tokio::test]
pub(super) async fn a_report_never_renames_somebody_elses_track() {
    let h = harness();
    h.report(&h.beta, "phone", "The Name", "1").await;
    h.report(&h.stranger, "tablet", "Another Name", "2").await;
    assert_eq!(h.title(), "The Name");
    // Holding it is still theirs to say.
    assert_eq!(h.refs().len(), 2);
}

/// Nor those of a file the server filed: they are the operator's.
#[tokio::test]
pub(super) async fn a_members_report_never_renames_the_archive() {
    let h = harness();
    h.report(&h.alpha, "desktop", "Filed", "1").await;
    h.db.set_archived_path(HASH, "archive/file.flac").unwrap();
    h.db.forget_holdings("alpha", "desktop", &[HASH.to_string()])
        .unwrap();

    h.report(&h.beta, "phone", "Another Name", "2").await;
    assert_eq!(h.title(), "Filed");

    h.report(&h.alpha, "desktop", "Filed Again", "1").await;
    assert_eq!(h.title(), "Filed Again", "the operator may correct it");
}

/// Device ids are chosen by the clients: two accounts may have picked the same one.
#[tokio::test]
pub(super) async fn two_accounts_with_one_device_id_keep_their_own_holdings() {
    let h = harness();
    h.report(&h.beta, "phone", "A Song", "beta-file").await;
    h.report(&h.stranger, "phone", "A Song", "stranger-file")
        .await;
    assert_eq!(
        h.refs(),
        vec![
            ("beta".to_string(), Some("beta-file".to_string())),
            ("stranger".to_string(), Some("stranger-file".to_string())),
        ]
    );
}

/// What another account holds under the same device id does not count as already here.
#[tokio::test]
pub(super) async fn a_namesake_device_hides_nothing_that_is_missing() {
    let h = harness();
    for device in ["phone", "laptop"] {
        h.db.upsert_node(
            device,
            "beta",
            crate::db::NodeName::KeepOr(device),
            "wander",
            None,
            None,
        )
        .unwrap();
    }
    h.report(&h.beta, "laptop", "A Song", "1").await;
    h.report(&h.stranger, "phone", "A Song", "2").await;
    let missing = h.db.missing_on_device("beta", "phone", 10).unwrap();
    assert_eq!(missing.len(), 1);
}
