//! Tests for the core `Db` methods, one file per subject.

mod device_keys;
mod erasure;
mod handoff;
mod jam_recaps;
mod migration_order;
mod node_client_type;
mod node_naming;
#[cfg(unix)]
mod permissions;
mod proxy_cache;
mod query_cost;
mod read_pool;
mod retention;
mod scrobble_time;
mod sealed_notes;
mod settings_vault;
mod synced;
mod vault;

/// Leaves at `path` the empty database that an Agro of schema `version` would have made.
pub(crate) fn old_database(path: &std::path::Path, version: usize) {
    let conn = rusqlite::Connection::open(path).unwrap();
    super::pool::tune_writer(&conn).unwrap();
    let db = super::Db {
        conn: std::sync::Arc::new(std::sync::Mutex::new(conn)),
        readers: std::sync::Arc::new(super::pool::ReadPool::empty()),
    };
    db.init_schema().unwrap();
    let conn = db.conn.lock().unwrap();
    for migration in &super::migrations::MIGRATIONS[..version] {
        conn.execute_batch(migration).unwrap();
    }
    conn.pragma_update(None, "user_version", version as i64)
        .unwrap();
}
