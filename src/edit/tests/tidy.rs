//! "Tidy up": what a check finds in a real folder, what it suggests, and who may ask.

mod access;
mod fixing;
mod problems;
mod scanning;

use super::*;
use crate::edit::tidy::{Accepted, Finding, FindingKind, TidyState};
use crate::edit::{TagValues, TidyStatus};
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use axum::Json;

/// The smallest PNG that says how large it is: a signature and the header with its size.
fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    bytes.extend_from_slice(&13u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

/// A song with every tag a check looks for.
fn complete(artist: &str, album: &str, title: &str, track_no: u32) -> TagValues {
    TagValues {
        album_artist: Some(artist.to_string()),
        year: Some(2019),
        genre: Some("Dream pop".to_string()),
        ..values(artist, album, title, track_no)
    }
}

/// An album of `songs` complete songs in `folder`, each changed by `alter`, with a good cover.
fn album(root: &Path, folder: &str, songs: u32, alter: impl Fn(u32, &mut TagValues)) {
    for n in 1..=songs {
        let mut tags = complete("Lumen Drift", "Tidewater", &format!("Song {n}"), n);
        alter(n, &mut tags);
        track(root, &format!("{folder}/{n:02} - Song.wav"), &tags);
    }
    std::fs::write(root.join(folder).join("cover.png"), png(1200, 1200)).unwrap();
}

type Editor = (AppState, Extension<AuthedUser>, HeaderMap);

async fn status((state, user, headers): &Editor) -> TidyStatus {
    crate::edit::tidy_status(State(state.clone()), user.clone(), headers.clone())
        .await
        .unwrap()
        .0
}

/// Checks the whole folder and waits until it is over.
async fn check(editor: &Editor) -> TidyStatus {
    let (state, user, headers) = editor;
    let started =
        crate::edit::start_tidy(State(state.clone()), user.clone(), headers.clone()).await;
    assert_eq!(started.into_response().status(), 202);
    for _ in 0..500 {
        if !state.edit.tidy.is_running() {
            return status(editor).await;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the check never finished");
}

async fn listed((state, user, headers): &Editor, kind: FindingKind) -> Vec<Finding> {
    let query = Query(crate::edit::tidy::FindingsQuery { kind, offset: 0 });
    crate::edit::tidy_findings(State(state.clone()), user.clone(), headers.clone(), query)
        .await
        .unwrap()
        .0
        .findings
}

async fn accept(
    (state, user, headers): &Editor,
    ids: &[&str],
    kinds: &[FindingKind],
    except: &[&str],
) -> crate::edit::Fixes {
    let owned = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect();
    let accepted = Accepted {
        ids: owned(ids),
        kinds: kinds.to_vec(),
        except: owned(except),
    };
    let body = Json(accepted);
    crate::edit::tidy_fixes(State(state.clone()), user.clone(), headers.clone(), body)
        .await
        .unwrap()
        .0
}

/// The kinds of problem found, with how many of each.
fn counts(status: &TidyStatus) -> Vec<(FindingKind, u64)> {
    status.kinds.iter().map(|k| (k.kind, k.count)).collect()
}
