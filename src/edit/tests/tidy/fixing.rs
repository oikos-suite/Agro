//! From accepted problems to files on disk and back, through the editor's own batches.

use super::*;
use crate::edit::{tags, EditRequest};
use axum::extract::Path as AxumPath;
use axum::http::StatusCode;
use FindingKind::*;

async fn apply((state, user, headers): &Editor, request: EditRequest) -> Response {
    let (state, user, headers) = (State(state.clone()), user.clone(), headers.clone());
    crate::edit::apply_batch(state, user, headers, Json(request))
        .await
        .into_response()
}

fn tags_of(root: &Path, path: &str) -> TagValues {
    tags::read(&root.join(path)).unwrap().values
}

#[tokio::test]
async fn accepted_fixes_become_one_batch_that_undo_takes_back() {
    let root = library("tidy-fix");
    // Songs 3 and 4 lack two tags: two problems of the same files.
    album(&root, "a", 4, |n, tags| {
        if n > 2 {
            (tags.year, tags.genre) = (None, None);
        }
    });
    let editor = editor(&root);
    let before = check(&editor).await;
    assert_eq!(counts(&before), vec![(MissingYear, 1), (MissingGenre, 1)]);

    let mut fixes = accept(&editor, &[], &[MissingYear, MissingGenre], &[]).await;
    assert!(fixes.changed.is_empty());
    assert_eq!(fixes.requests.len(), 1);
    let request = fixes.requests.remove(0);
    let paths: Vec<&str> = request.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, vec!["a/03 - Song.wav", "a/04 - Song.wav"]);

    let started = apply(&editor, request).await;
    assert_eq!(started.status(), StatusCode::ACCEPTED);
    let id = body(started).await["batchId"].as_str().unwrap().to_string();
    assert_eq!(settled(&editor.0, &id).await, "applied");
    let fixed = tags_of(&root, "a/03 - Song.wav");
    assert_eq!(
        (fixed.year, fixed.genre.as_deref()),
        (Some(2019), Some("Dream pop"))
    );
    // The list follows without another check.
    assert_eq!(counts(&status(&editor).await), vec![]);

    let (state, user, headers) = editor.clone();
    let undone = crate::edit::undo_batch(State(state), user, headers, AxumPath(id.clone())).await;
    assert_eq!(undone.into_response().status(), StatusCode::ACCEPTED);
    assert_eq!(settled(&editor.0, &id).await, "undone");
    assert_eq!(tags_of(&root, "a/03 - Song.wav").year, None);
    let after = status(&editor).await;
    assert_eq!(counts(&after), counts(&before));
}

#[tokio::test]
async fn fixing_one_problem_leaves_the_others_of_the_album_fixable() {
    let root = library("tidy-one-by-one");
    album(&root, "a", 2, |n, tags| {
        if n == 2 {
            (tags.year, tags.genre) = (None, None);
        }
    });
    let editor = editor(&root);
    check(&editor).await;
    let genre = listed(&editor, MissingGenre).await[0].id.clone();
    for kind in [MissingYear, MissingGenre] {
        let id = listed(&editor, kind).await[0].id.clone();
        let mut fixes = accept(&editor, &[&id], &[], &[]).await;
        assert!(fixes.changed.is_empty(), "{:?}", fixes.changed);
        let started = apply(&editor, fixes.requests.remove(0)).await;
        let batch = body(started).await["batchId"].as_str().unwrap().to_string();
        assert_eq!(settled(&editor.0, &batch).await, "applied");
        if kind == MissingYear {
            let still = listed(&editor, MissingGenre).await;
            assert_eq!(still[0].id, genre, "a problem keeps its id");
        }
    }
    assert_eq!(counts(&status(&editor).await), vec![]);
}

#[tokio::test]
async fn a_file_changed_since_the_check_is_left_out_and_then_refused() {
    let root = library("tidy-stale");
    album(&root, "a", 4, |n, tags| {
        if n > 2 {
            tags.year = None;
        }
    });
    let editor = editor(&root);
    check(&editor).await;
    let early = accept(&editor, &[], &[MissingYear], &[]).await;

    let mut theirs = tags_of(&root, "a/03 - Song.wav");
    theirs.title = Some("Renamed by another tagger".into());
    tags::write(&root.join("a/03 - Song.wav"), &theirs).unwrap();

    // Asked again, the file is left out and named.
    let late = accept(&editor, &[], &[MissingYear], &[]).await;
    assert_eq!(late.changed, vec!["a/03 - Song.wav"]);
    let paths: Vec<&str> = late.requests[0]
        .files
        .iter()
        .map(|f| f.path.as_str())
        .collect();
    assert_eq!(paths, vec!["a/04 - Song.wav"]);

    // The requests handed out before the change are refused whole.
    let refused = apply(&editor, early.requests[0].clone()).await;
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    let said = body(refused).await;
    assert!(said["error"]
        .as_str()
        .unwrap()
        .contains("changed by something else"));
    assert_eq!(tags_of(&root, "a/04 - Song.wav").year, None);
}

#[tokio::test]
async fn all_of_a_kind_but_the_skipped_ones() {
    let root = library("tidy-except");
    for folder in ["a", "b", "c"] {
        album(&root, folder, 3, |n, tags| {
            *tags = complete(folder, folder, &format!("{folder} {n}"), n);
            tags.year = [Some(2019), Some(2019), None][n as usize - 1];
        });
    }
    // One with nothing to go by is never part of "all".
    album(&root, "d", 1, |_, tags| {
        *tags = complete("d", "d", "d", 1);
        tags.year = None;
    });
    let editor = editor(&root);
    let status = check(&editor).await;
    assert_eq!((status.kinds[0].count, status.kinds[0].fixable), (4, 3));
    let found = listed(&editor, MissingYear).await;
    assert!(found[3].fix.is_none(), "the ones without a fix come last");
    let skipped = found.iter().find(|f| f.folder == "b").unwrap();
    let fixes = accept(&editor, &[], &[MissingYear], &[&skipped.id]).await;
    let paths: Vec<&str> = fixes.requests[0]
        .files
        .iter()
        .map(|f| f.path.as_str())
        .collect();
    assert_eq!(paths, vec!["a/03 - Song.wav", "c/03 - Song.wav"]);
    let unknown = accept(&editor, &["../../etc/passwd"], &[], &[]).await;
    assert!(unknown.requests.is_empty() && unknown.changed.is_empty());
}

#[tokio::test]
async fn a_moved_album_is_followed_without_calling_its_old_folder_unreadable() {
    let root = library("tidy-moved");
    album(&root, "incoming", 2, |_, tags| tags.year = None);
    let editor = editor(&root);
    check(&editor).await;
    let files = ["incoming/01 - Song.wav", "incoming/02 - Song.wav"];
    let request = EditRequest {
        label: None,
        files: files
            .iter()
            .map(|path| crate::edit::FileEdit {
                path: path.to_string(),
                tags: Default::default(),
                seen: None,
            })
            .collect(),
        organize: true,
    };
    let started = apply(&editor, request).await;
    let id = body(started).await["batchId"].as_str().unwrap().to_string();
    assert_eq!(settled(&editor.0, &id).await, "applied");
    let after = status(&editor).await;
    assert_eq!(counts(&after), vec![(MissingYear, 1)]);
    assert_eq!(
        listed(&editor, MissingYear).await[0].folder,
        "Lumen Drift/Tidewater"
    );
    assert_eq!(after.last.unwrap().files, 2);
}
