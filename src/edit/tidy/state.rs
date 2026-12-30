//! How far the check that is running has got. In memory only: a restart stops a check, and the
//! last finished list is in the database.

use crate::lock::LockExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    #[default]
    Idle,
    /// Walking the folder to see how much there is.
    Counting,
    /// Reading each file that changed since the last check.
    Reading,
    /// Looking for problems in what was read.
    Comparing,
}

/// How the last check of this process ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Finished,
    Cancelled,
    Failed(String),
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub phase: Phase,
    pub done: u64,
    pub total: u64,
    /// The folder being read.
    pub folder: String,
    pub outcome: Option<Outcome>,
}

#[derive(Default)]
pub struct TidyState {
    progress: Mutex<Progress>,
    cancel: AtomicBool,
    /// Held while a list of problems is written, so a check and a batch that ends beside it do not
    /// write two at once.
    pub listing: Mutex<()>,
}

impl TidyState {
    pub fn progress(&self) -> Progress {
        self.progress.lock_recover().clone()
    }

    pub fn is_running(&self) -> bool {
        self.progress.lock_recover().phase != Phase::Idle
    }

    /// Claims the one place there is for a check. `false` when one is already running.
    pub fn begin(&self) -> bool {
        let mut progress = self.progress.lock_recover();
        if progress.phase != Phase::Idle {
            return false;
        }
        self.cancel.store(false, Ordering::Relaxed);
        *progress = Progress {
            phase: Phase::Counting,
            ..Default::default()
        };
        true
    }

    pub fn end(&self, outcome: Outcome) {
        *self.progress.lock_recover() = Progress {
            outcome: Some(outcome),
            ..Default::default()
        };
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    pub fn enter(&self, phase: Phase) {
        self.progress.lock_recover().phase = phase;
    }

    pub fn counted(&self, more: u64) {
        self.progress.lock_recover().total += more;
    }

    pub fn reading(&self, folder: &str) {
        self.progress.lock_recover().folder = folder.to_string();
    }

    pub fn read_one(&self) {
        self.progress.lock_recover().done += 1;
    }
}
