//! Who may open a playlist, and who may change it.
//!
//! The playlists themselves are `db::playlists`; what clients ask for is `schema::playlists`.

pub(crate) mod access;
pub(crate) mod visibility;
