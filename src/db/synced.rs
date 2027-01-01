//! What an account keeps in step between its devices, and how fresh each part is.

use rusqlite::{params, Result};

use super::Db;

/// One device: what it last told this server, and when.
pub struct SyncedDevice {
    pub device_id: String,
    /// How many songs it has said it holds.
    pub tracks: i64,
    pub last_backup_at: Option<String>,
    pub last_heard: Option<LastHeard>,
}

/// The last thing played on a device. Under a sealed session the names are placeholders, and the
/// real ones are in `encrypted_payload`, which this server cannot open.
pub struct LastHeard {
    pub track_title: String,
    pub artist_name: String,
    pub at: String,
    pub encrypted_payload: Option<String>,
}

/// How many there are of something, and when the last one came.
pub struct Kept {
    pub count: i64,
    pub at: Option<String>,
}

impl Db {
    /// Every device of the account, whichever spoke last first.
    pub fn synced_devices(&self, user_id: &str) -> Result<Vec<SyncedDevice>> {
        let conn = self.read();
        let mut stmt = conn.prepare(
            "SELECT n.device_id,
                    (SELECT COUNT(*) FROM device_holdings d
                      WHERE d.user_id = n.user_id AND d.device_id = n.device_id),
                    (SELECT MAX(b.created_at) FROM vault_backups b
                      WHERE b.user_id = n.user_id AND b.device_id = n.device_id),
                    h.updated_at, h.track_title, h.artist_name, h.encrypted_payload
               FROM registered_nodes n
               LEFT JOIN handoff_state h
                      ON h.user_id = n.user_id AND h.device_id = n.device_id
              WHERE n.user_id = ?1
              ORDER BY n.last_seen_at DESC",
        )?;
        let devices = stmt.query_map(params![user_id], |row| {
            let last_heard = match row.get::<_, Option<String>>(3)? {
                Some(at) => Some(LastHeard {
                    track_title: row.get(4)?,
                    artist_name: row.get(5)?,
                    at,
                    encrypted_payload: row.get(6)?,
                }),
                None => None,
            };
            Ok(SyncedDevice {
                device_id: row.get(0)?,
                tracks: row.get(1)?,
                last_backup_at: row.get(2)?,
                last_heard,
            })
        })?;
        devices.collect()
    }

    /// The plays every device adds to, and reads back.
    pub fn synced_plays(&self, user_id: &str) -> Result<Kept> {
        self.kept(
            "SELECT COUNT(*), MAX(played_at) FROM scrobbles WHERE user_id = ?1",
            user_id,
        )
    }

    /// The account's own playlists.
    pub fn synced_playlists(&self, user_id: &str) -> Result<Kept> {
        self.kept(
            "SELECT COUNT(*), MAX(updated_at) FROM playlists WHERE user_id = ?1",
            user_id,
        )
    }

    fn kept(&self, query: &str, user_id: &str) -> Result<Kept> {
        self.read().query_row(query, params![user_id], |row| {
            Ok(Kept {
                count: row.get(0)?,
                at: row.get(1)?,
            })
        })
    }
}
