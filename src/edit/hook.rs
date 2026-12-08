//! Telling the music server to look again, and waiting until it has.

use crate::AppState;
use std::time::Duration;

/// How long a rescan may take before the batch carries on without it. A large library can take
/// minutes; one that has not answered in ten is not going to.
pub const SCAN_TIMEOUT: Duration = Duration::from_secs(10 * 60);

pub const NO_HOOK: &str =
    "AGRO_ARCHIVE_HOOK is not set, so the server was not asked to rescan: it sees the changes at its next scan";

/// Which half of a batch just finished, so a hook can tell them apart if it wants to.
#[derive(Clone, Copy)]
pub enum Phase {
    Moves,
    Tags,
}

impl Phase {
    fn name(self) -> &'static str {
        match self {
            Phase::Moves => "moves",
            Phase::Tags => "tags",
        }
    }
}

/// Runs `AGRO_ARCHIVE_HOOK` and waits for it, unlike an upload which fires it and moves on.
///
/// Navidrome keeps plays, stars and ratings across a rename, and across a tag change, but not
/// across both at once: a file that moved *and* changed looks like one deleted and another added.
/// So a batch moves files, rescans, retags, rescans, and the second step must not start before the
/// first scan is over. A hook that returns once the scan has finished (see the editor docs for one
/// that polls `getScanStatus`) gives exactly that. `AGRO_ARCHIVED_PATH` names the first folder the
/// phase touched, so a hook written for uploads keeps working.
///
/// Returns why the rescan could not be confirmed, if it could not. Nothing is undone for that: the
/// files are already right, and the next scan will find them.
pub async fn rescan(state: &AppState, phase: Phase, folder: &str) -> Option<String> {
    let Some(command) = state.storage.archive_hook.clone() else {
        return Some(NO_HOOK.to_string());
    };
    let root = state.storage.library_root.clone().unwrap_or_default();
    let run = tokio::process::Command::new("sh")
        .arg("-c")
        .arg(&command)
        .env("AGRO_ARCHIVED_PATH", folder)
        .env("AGRO_ARCHIVED_ABS", root.join(folder))
        .env("AGRO_EDIT_PHASE", phase.name())
        .kill_on_drop(true)
        .output();
    match tokio::time::timeout(SCAN_TIMEOUT, run).await {
        Ok(Ok(out)) if out.status.success() => None,
        Ok(Ok(out)) => Some(format!(
            "the rescan hook exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )),
        Ok(Err(err)) => Some(format!("the rescan hook could not run: {err}")),
        Err(_) => Some(format!(
            "the rescan hook did not finish within {} minutes",
            SCAN_TIMEOUT.as_secs() / 60
        )),
    }
}
