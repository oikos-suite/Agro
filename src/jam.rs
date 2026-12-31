//! Listening to one queue together: what the room hears now, and what it keeps afterwards.
//!
//! The queue itself is `db::jam`; what clients ask for is `schema::jam` and `schema::jam_recap`.

pub(crate) mod clock;
pub(crate) mod recap;
mod recap_forget;
