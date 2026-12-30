//! "Tidy up": looking for problems in the library folder, and suggesting fixes.
//!
//! A check runs when somebody asks for one, never on its own. It reads every file that changed
//! since the last one ([`scan`]), keeps what it read in the database, and writes the list of
//! problems from there ([`analyse`]). A fix is suggested only where the files themselves say what
//! is right; everything else is for the album editor. Accepted fixes become ordinary edit requests
//! ([`fixes`]), so previewing, applying, the journal and undo are the editor's own.
//!
//! Nothing here deletes a file, asks another service, or writes to the library.

mod album;
mod analyse;
mod duplicates;
mod finding;
mod fixes;
mod gaps;
mod keys;
mod numbers;
mod read;
mod routes;
mod scan;
mod split;
mod state;

pub use finding::{Entry, EntryKind, Example, Finding, FindingKind, Found, SongCopy, Spelling};
pub use fixes::{Accepted, Fixes};
pub use keys::Keys;
pub use routes::{
    __path_cancel_tidy, __path_start_tidy, __path_tidy_findings, __path_tidy_fixes,
    __path_tidy_status, cancel_tidy, start_tidy, tidy_findings, tidy_fixes, tidy_status,
    FindingsPage, KindTotal, LastCheck, TidyStatus,
};
pub use scan::follow;
pub use state::{Phase, TidyState};
#[cfg(test)]
pub use {routes::FindingsQuery, scan::whole, state::Outcome};
