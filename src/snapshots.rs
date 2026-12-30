//! Copies of the database the server keeps for itself: one before an update changes the schema, and
//! one a day.
//!
//! Migrations only go forward, so without the first there is no way back from an update that went
//! wrong; the second is for a file that got damaged. Both lie in one folder beside the database,
//! which is enough for either of those and no help at all when the disk itself is lost.
//!
//! Two rules shape the rest. A copy is made by SQLite (`VACUUM INTO`) from a connection of its own,
//! never by copying a file that is being written, so it neither tears nor makes anybody wait. And a
//! copy outlives what was deleted since, so how long each may live is bounded: see [`shelf`].

mod config;
mod copy;
mod daily;
mod disk;
mod shelf;
#[cfg(test)]
mod tests;
mod update;

pub use config::Config;

use std::path::{Path, PathBuf};

use crate::db::Db;

/// How often the daily copy is considered. More often than once a day because this is also what
/// takes a deleted account out of the copies that still have it.
const PASS_EVERY: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// Opens the server's database, bringing it up to date only once a copy of it is safe.
pub fn open_database(database: &Path, config: &Config) -> Result<Db, Box<dyn std::error::Error>> {
    update::copy_before(database, config, chrono::Utc::now())?;
    Ok(Db::new(database)?)
}

/// Keeps the daily copies for as long as the server runs.
pub fn spawn(db: Db, database: PathBuf, config: Config) {
    tokio::spawn(async move {
        let folder = config.dir.display().to_string();
        let mut ticker = tokio::time::interval(PASS_EVERY);
        loop {
            ticker.tick().await;
            let (db, database, config) = (db.clone(), database.clone(), config.clone());
            let pass = move || daily::pass(&db, &database, &config, chrono::Utc::now());
            match tokio::task::spawn_blocking(pass).await {
                Ok(Ok(_)) => {}
                Ok(Err(why)) => tracing::warn!("No daily copy of the database in {folder}: {why}"),
                Err(panic) => tracing::error!("The daily copy of the database stopped: {panic}"),
            }
        }
    });
}
