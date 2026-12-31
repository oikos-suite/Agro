//! Running a statement without compiling it again.
//!
//! `Connection::execute` and `Connection::query_row` compile their SQL on every call, which took a
//! quarter of the server's time under load. These keep the compiled statement on the connection, as
//! `Connection::prepare_cached` does. Everything a client can ask for goes through one of the three;
//! what runs once, or whose text differs from one call to the next, has nothing to gain from it.

use rusqlite::{Connection, Params, Result, Row};

/// How many compiled statements a connection keeps. More than there are in `db/`, so that the ones
/// in use are never dropped to make room for each other.
pub(super) const CAPACITY: usize = 512;

pub(crate) trait CachedStatements {
    /// [`Connection::execute`], compiled once.
    fn execute_cached<P: Params>(&self, sql: &str, params: P) -> Result<usize>;

    /// [`Connection::query_row`], compiled once.
    fn query_row_cached<T, P, F>(&self, sql: &str, params: P, read: F) -> Result<T>
    where
        P: Params,
        F: FnOnce(&Row<'_>) -> Result<T>;
}

impl CachedStatements for Connection {
    fn execute_cached<P: Params>(&self, sql: &str, params: P) -> Result<usize> {
        self.prepare_cached(sql)?.execute(params)
    }

    fn query_row_cached<T, P, F>(&self, sql: &str, params: P, read: F) -> Result<T>
    where
        P: Params,
        F: FnOnce(&Row<'_>) -> Result<T>,
    {
        self.prepare_cached(sql)?.query_row(params, read)
    }
}
