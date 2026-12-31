//! Copies of real databases, in folders of their own.

mod config;
mod daily;
mod retention;
mod update;

use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, TimeZone, Utc};
use rusqlite::Connection;

use super::shelf::{self, Kind, Snapshot};
use super::Config;
use crate::db::identity::{AccountState, Role};
use crate::db::{old_database, schema_version, Db};

/// The schema from before passphrases were hashed, which the most migrations have to run on.
const OLD: i64 = 8;

/// A server's data folder, removed when the test is over.
struct Home(PathBuf);

impl Home {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("agro-snapshots-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        Home(dir)
    }

    fn database(&self) -> PathBuf {
        self.0.join("agro_data.db")
    }

    fn config(&self) -> Config {
        Config::read(|_| None, &self.database(), None).unwrap()
    }

    /// With a database an older Agro left, and one account in it, `alpha`.
    fn with_old_database() -> Self {
        let home = Home::new();
        old_database(&home.database(), OLD as usize);
        home.sql(
            "INSERT INTO users (id, username, api_key, created_at)
             VALUES ('1', 'alpha', 'open sesame', '2026-01-01T00:00:00+00:00')",
        );
        home
    }

    fn sql(&self, statement: &str) {
        let conn = Connection::open(self.database()).unwrap();
        conn.execute_batch(statement).unwrap();
    }

    fn copies(&self, kind: Kind) -> Vec<Snapshot> {
        shelf::list(&self.config().dir, kind).unwrap()
    }

    /// Everything in the folder of the copies, by name.
    fn files(&self) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.config().dir) else {
            return Vec::new();
        };
        let mut names: Vec<_> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn add_account(db: &Db, name: &str) {
    db.create_account(name, "open sesame", Role::Member, AccountState::Active)
        .unwrap();
}

fn version_of(database: &Path) -> i64 {
    Connection::open(database)
        .unwrap()
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

/// Noon, `days` days into the test.
fn day(days: i64) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 1, 12, 0, 0).unwrap() + Duration::days(days)
}

/// An empty file with the name of a copy, for the rules that only read names.
fn stand_in(dir: &Path, kind: Kind, version: i64, taken: DateTime<Utc>) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(Snapshot::named(dir, kind, version, taken).path, "").unwrap();
}
