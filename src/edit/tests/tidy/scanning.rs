//! The check itself: progress, stopping, what a second one reads, and what it cannot read.

use super::*;
use crate::edit::tidy::{Outcome, Phase};
use crate::lock::LockExt;

/// How many files a check opened, told by the database: a row is written for each.
fn rows(state: &AppState) -> Vec<(String, i64)> {
    let conn = state.db.conn.lock_recover();
    let mut stmt = conn
        .prepare("SELECT path, modified FROM tidy_files ORDER BY path")
        .unwrap();
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    rows.map(Result::unwrap).collect()
}

#[tokio::test]
async fn a_tidy_library_has_nothing_to_tidy() {
    let root = library("tidy-clean");
    album(&root, "Lumen Drift/Tidewater", 3, |_, _| {});
    let editor = editor(&root);
    assert!(
        status(&editor).await.last.is_none(),
        "nothing before the first check"
    );
    let after = check(&editor).await;
    assert_eq!(counts(&after), vec![]);
    let last = after.last.unwrap();
    assert_eq!((last.files, last.writable), (3, true));
    assert_eq!(after.phase, Phase::Idle);
    assert!(after.error.is_none() && !after.cancelled);
}

#[tokio::test]
async fn a_second_check_reads_only_what_changed() {
    let root = library("tidy-again");
    album(&root, "a", 2, |_, _| {});
    album(&root, "b", 1, |_, tags| tags.album = Some("Other".into()));
    let editor = editor(&root);
    check(&editor).await;
    // A row that was not read again keeps the mark; one that was loses it.
    let mark = "UPDATE tidy_files SET facts_json = json_set(facts_json, '$.duration_ms', 77)";
    editor.0.db.conn.lock_recover().execute(mark, []).unwrap();
    let mut tags = complete("Lumen Drift", "Tidewater", "Song 1", 1);
    tags.genre = None;
    track(&root, "a/01 - Song.wav", &tags);
    std::fs::remove_dir_all(root.join("b")).unwrap();

    let after = check(&editor).await;
    assert_eq!(counts(&after), vec![(FindingKind::MissingGenre, 1)]);
    let kept = editor.0.db.tidy_folder("a").unwrap();
    let marked: Vec<(&str, bool)> = kept
        .iter()
        .map(|e| (e.name(), e.facts.duration_ms == 77))
        .collect();
    assert_eq!(
        marked,
        vec![
            ("01 - Song.wav", false),
            ("02 - Song.wav", true),
            ("cover.png", true)
        ]
    );
    assert!(rows(&editor.0)
        .iter()
        .all(|(path, _)| path.starts_with("a/")));
}

#[tokio::test]
async fn one_check_at_a_time_and_none_while_a_batch_writes() {
    let root = library("tidy-busy");
    album(&root, "a", 1, |_, _| {});
    let editor = editor(&root);
    let start = || {
        let (state, user, headers) = editor.clone();
        async move {
            let answer = crate::edit::start_tidy(State(state), user, headers).await;
            body(answer.into_response()).await["code"].clone()
        }
    };
    assert!(editor.0.edit.tidy.begin());
    assert_eq!(start().await, "EDIT_CHECKING");
    editor.0.edit.tidy.end(Outcome::Finished);
    let writing = crate::edit::write_lock(&editor.0).unwrap();
    assert_eq!(start().await, "EDIT_BUSY");
    drop(writing);
    check(&editor).await;
}

#[tokio::test]
async fn a_stopped_check_leaves_the_last_list_in_place() {
    let root = library("tidy-stop");
    album(&root, "a", 2, |_, tags| tags.year = None);
    let (state, ..) = editor(&root);
    let tidy = TidyState::default();
    assert!(tidy.begin());
    let ended = crate::edit::tidy::whole(&state.db, &root, &tidy).unwrap();
    assert_eq!(ended, Outcome::Finished);
    tidy.end(ended);

    std::fs::remove_dir_all(root.join("a")).unwrap();
    assert!(tidy.begin());
    tidy.cancel();
    let ended = crate::edit::tidy::whole(&state.db, &root, &tidy).unwrap();
    assert_eq!(ended, Outcome::Cancelled);
    let counts = state.db.tidy_counts().unwrap();
    assert_eq!((counts.len(), counts[0].count), (1, 1));

    tidy.end(ended);
    assert!(tidy.begin(), "a stopped check makes room for the next");
    assert!(!tidy.is_cancelled());
}

#[tokio::test]
async fn a_library_that_went_away_fails_the_check_and_keeps_the_list() {
    let root = library("tidy-gone");
    album(&root, "a", 1, |_, tags| tags.year = None);
    let editor = editor(&root);
    check(&editor).await;
    std::fs::remove_dir_all(&root).unwrap();
    let after = check(&editor).await;
    assert!(after
        .error
        .as_ref()
        .is_some_and(|said| said.contains("cannot read")));
    assert_eq!(counts(&after), vec![(FindingKind::MissingYear, 1)]);
}

#[tokio::test]
async fn what_cannot_be_read_is_listed_until_it_can() {
    let root = library("tidy-broken");
    album(&root, "a", 1, |_, _| {});
    std::fs::write(root.join("a/broken.flac"), b"not audio").unwrap();
    let editor = editor(&root);
    assert_eq!(
        counts(&check(&editor).await),
        vec![(FindingKind::Unreadable, 1)]
    );
    let found = listed(&editor, FindingKind::Unreadable).await;
    assert_eq!(found[0].examples[0].path, "a/broken.flac");
    assert!(found[0]
        .error
        .as_deref()
        .is_some_and(|e| e.contains("unreadable")));
    assert!(found[0].fix.is_none());

    std::fs::remove_file(root.join("a/broken.flac")).unwrap();
    assert_eq!(counts(&check(&editor).await), vec![]);
}

#[cfg(unix)]
#[tokio::test]
async fn links_and_hidden_folders_are_not_followed() {
    let outside = library("tidy-outside");
    album(&outside, "x", 1, |_, tags| tags.year = None);
    let root = library("tidy-links");
    album(&root, "a", 1, |_, _| {});
    album(&root, ".agro-edits", 1, |_, tags| tags.year = None);
    std::os::unix::fs::symlink(outside.join("x"), root.join("linked")).unwrap();
    std::os::unix::fs::symlink(
        outside.join("x/01 - Song.wav"),
        root.join("a/02 - Song.wav"),
    )
    .unwrap();
    let after = check(&editor(&root)).await;
    assert_eq!(after.last.unwrap().files, 1);
    assert_eq!(after.kinds.len(), 0);
}
