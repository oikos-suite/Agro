//! Running a journaled batch forwards (apply) or backwards (undo), in the background.
//!
//! A request journals the batch and returns at once; this carries it out. A batch can wait on two
//! rescans, which can take minutes, and nothing about that should hold an HTTP request open. The
//! dashboard hears how it ended over the socket (`EDIT_BATCH`) or from the history.

use super::change::{parent_of, Change};
use super::hook::{self, Phase};
use super::{cover, files, steps, tidy};
use crate::db::edits::BatchState;
use crate::AppState;
use serde_json::json;
use std::path::{Path, PathBuf};
use tokio::sync::OwnedMutexGuard;

/// Applies `changes`, journaled as `batch_id`, holding the editor's write lock until done.
pub fn spawn_apply(
    state: AppState,
    account: String,
    batch_id: String,
    changes: Vec<Change>,
    guard: OwnedMutexGuard<()>,
) {
    tokio::spawn(async move {
        let outcome = apply(&state, &batch_id, &changes).await;
        tidy::follow(&state, &batch_id).await;
        finish(&state, &account, &batch_id, outcome, BatchState::Applied);
        drop(guard);
    });
}

/// Reverses whichever of the batch's changes are in effect, newest first.
pub fn spawn_undo(state: AppState, account: String, batch_id: String, guard: OwnedMutexGuard<()>) {
    tokio::spawn(async move {
        let outcome = undo(&state, &batch_id).await;
        tidy::follow(&state, &batch_id).await;
        finish(&state, &account, &batch_id, outcome, BatchState::Undone);
        drop(guard);
    });
}

/// Notes are things worth knowing that did not stop the batch, such as a rescan that timed out.
type Outcome = Result<Vec<String>, String>;

fn finish(state: &AppState, account: &str, batch_id: &str, outcome: Outcome, done: BatchState) {
    let (batch_state, note) = match outcome {
        Ok(notes) => (done, Some(notes.join("; ")).filter(|n| !n.is_empty())),
        Err(error) => (BatchState::Failed, Some(error)),
    };
    if let Err(err) = state
        .db
        .set_edit_batch_state(batch_id, batch_state, note.as_deref())
    {
        tracing::error!("edit: could not record how batch {batch_id} ended: {err}");
    }
    state.ws_hub.notify_user(
        account,
        "EDIT_BATCH",
        json!({ "batchId": batch_id, "state": batch_state.as_str(), "note": note }),
    );
}

fn root_of(state: &AppState) -> Result<PathBuf, String> {
    state
        .storage
        .library_root
        .clone()
        .ok_or_else(|| "no library folder is set up".to_string())
}

async fn step(root: &Path, change: &Change, forward: bool) -> Result<(), String> {
    let root = root.to_path_buf();
    let change = change.clone();
    tokio::task::spawn_blocking(move || match forward {
        true => steps::apply(&root, &change),
        false => steps::revert(&root, &change),
    })
    .await
    .map_err(|e| format!("a step stopped unexpectedly: {e}"))?
}

/// Marks one change in or out of effect, and keeps the upload index in step with it.
fn record(
    state: &AppState,
    batch_id: &str,
    seq: usize,
    change: &Change,
    done: bool,
) -> Result<(), String> {
    let journal = |e: rusqlite::Error| format!("the journal could not be updated: {e}");
    state
        .db
        .set_edit_change_done(batch_id, seq, done)
        .map_err(journal)?;
    match (change, done) {
        (Change::Move { from, to }, true) => state.db.move_archived_path(from, to),
        (Change::Move { from, to }, false) => state.db.move_archived_path(to, from),
        (Change::Tags { path, after, .. }, true) => state.db.retag_archived(path, after),
        (Change::Tags { path, before, .. }, false) => state.db.retag_archived(path, before),
        _ => Ok(()),
    }
    .map_err(journal)
}

async fn apply(state: &AppState, batch_id: &str, changes: &[Change]) -> Outcome {
    let root = root_of(state)?;
    let mut notes = Vec::new();
    let (moves, rest): (Vec<_>, Vec<_>) =
        changes.iter().enumerate().partition(|(_, c)| c.is_move());
    for phase in [(Phase::Moves, &moves), (Phase::Tags, &rest)] {
        let (phase, list) = phase;
        let Some((_, first)) = list.first() else {
            continue;
        };
        for (seq, change) in list {
            if let Err(error) = step(&root, change, true).await {
                // Whatever already happened is on disk: let the server see it before stopping.
                hook::rescan(state, phase, &first.folder()).await;
                return Err(error);
            }
            record(state, batch_id, *seq, change, true)?;
        }
        if matches!(phase, Phase::Moves) {
            prune_sources(&root, list.iter().map(|(_, c)| *c), true);
        }
        notes.extend(hook::rescan(state, phase, &first.folder()).await);
    }
    cover::refresh_cached(state, &root, changes).await;
    Ok(notes)
}

async fn undo(state: &AppState, batch_id: &str) -> Outcome {
    let root = root_of(state)?;
    let journal = state
        .db
        .edit_changes(batch_id)
        .map_err(|e| format!("the journal could not be read: {e}"))?;
    let in_effect: Vec<(usize, Change)> = journal
        .into_iter()
        .enumerate()
        .filter(|(_, (_, done))| *done)
        .map(|(seq, (change, _))| (seq, change))
        .rev()
        .collect();
    let (moves, rest): (Vec<_>, Vec<_>) = in_effect.into_iter().partition(|(_, c)| c.is_move());
    let mut notes = Vec::new();
    // The reverse of apply: tags back first, at the files' current places, then the moves.
    for (phase, list) in [(Phase::Tags, &rest), (Phase::Moves, &moves)] {
        let Some((_, first)) = list.first() else {
            continue;
        };
        for (seq, change) in list {
            if let Err(error) = step(&root, change, false).await {
                hook::rescan(state, phase, &first.folder()).await;
                return Err(format!("undo stopped: {error}"));
            }
            record(state, batch_id, *seq, change, false)?;
        }
        if matches!(phase, Phase::Moves) {
            prune_sources(&root, list.iter().map(|(_, c)| c), false);
        }
        notes.extend(hook::rescan(state, phase, &first.folder()).await);
    }
    let all: Vec<Change> = rest.into_iter().map(|(_, c)| c).collect();
    cover::refresh_cached(state, &root, &all).await;
    Ok(notes)
}

/// Removes the folders the moves emptied: the old ones after apply, the new ones after undo.
fn prune_sources<'a>(root: &Path, moves: impl Iterator<Item = &'a Change>, forward: bool) {
    for change in moves {
        if let Change::Move { from, to } = change {
            let left = if forward { from } else { to };
            files::prune_empty(root, &parent_of(left));
        }
    }
}
