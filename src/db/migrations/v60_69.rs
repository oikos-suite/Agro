//! Migrations 60 onwards. **Append only** — see the module comment in `migrations.rs`.

pub(super) const ENTRIES: &[&str] = &[
    // 60 — what "Tidy up" found in the library folder. See `edit::tidy`.
    //
    // `tidy_files` remembers what was read from each file with the size and time it had then, so a
    // second check opens only the files that changed. `tidy_findings` holds the problems by `run`:
    // a new list is written beside the one on screen, and `tidy_scan` moves to it in one step. All
    // three can be emptied at any time; the next check fills them again. A migration that changes
    // what is read from a file empties `tidy_files` with it.
    "CREATE TABLE IF NOT EXISTS tidy_files (
         path       TEXT PRIMARY KEY,
         folder     TEXT NOT NULL,
         kind       TEXT NOT NULL,
         size       INTEGER NOT NULL,
         modified   INTEGER NOT NULL,
         error      TEXT,
         facts_json TEXT NOT NULL,
         album_key  TEXT,
         spelling   TEXT,
         song_key   TEXT
     ) WITHOUT ROWID;
     CREATE INDEX IF NOT EXISTS idx_tidy_files_folder ON tidy_files(folder);
     CREATE INDEX IF NOT EXISTS idx_tidy_files_album ON tidy_files(album_key);
     CREATE INDEX IF NOT EXISTS idx_tidy_files_song ON tidy_files(song_key);
     CREATE TABLE IF NOT EXISTS tidy_findings (
         seq          INTEGER PRIMARY KEY,
         run          INTEGER NOT NULL,
         id           TEXT NOT NULL,
         kind         TEXT NOT NULL,
         fixable      INTEGER NOT NULL,
         finding_json TEXT NOT NULL,
         fix_json     TEXT
     );
     CREATE UNIQUE INDEX IF NOT EXISTS idx_tidy_findings_id ON tidy_findings(run, id);
     CREATE INDEX IF NOT EXISTS idx_tidy_findings_kind ON tidy_findings(run, kind, fixable);
     CREATE TABLE IF NOT EXISTS tidy_scan (
         id          INTEGER PRIMARY KEY CHECK (id = 1),
         run         INTEGER NOT NULL,
         finished_at INTEGER NOT NULL,
         files       INTEGER NOT NULL,
         writable    INTEGER NOT NULL
     );",
    // 61 — a holding belongs to an account's device. Device ids are chosen by the clients, so
    // two accounts may have picked the same one; `registered_nodes` has always allowed for it.
    "CREATE TABLE device_holdings_by_account (
         user_id      TEXT NOT NULL,
         device_id    TEXT NOT NULL,
         content_hash TEXT NOT NULL,
         local_ref    TEXT,
         reported_at  TEXT NOT NULL,
         PRIMARY KEY (user_id, device_id, content_hash)
     );
     INSERT INTO device_holdings_by_account (user_id, device_id, content_hash, local_ref, reported_at)
         SELECT user_id, device_id, content_hash, local_ref, reported_at FROM device_holdings;
     DROP TABLE device_holdings;
     ALTER TABLE device_holdings_by_account RENAME TO device_holdings;
     CREATE INDEX idx_holdings_user ON device_holdings(user_id, content_hash);",
    // 62 — names are looked up whatever their case, and an index only serves comparisons that use
    // its own collation. The ones there were compared bytes, so every lookup read the whole table.
    "CREATE INDEX idx_users_username_nocase ON users(username COLLATE NOCASE);
     CREATE INDEX idx_friendships_pair_nocase
         ON friendships(user_id COLLATE NOCASE, friend_id COLLATE NOCASE);
     CREATE INDEX idx_friendships_friend_nocase ON friendships(friend_id COLLATE NOCASE);",
    // 63 — an account's plays by artist and track. What a whole history has to say about one artist
    // (how often, since when) is read from here without opening a single play. See `db::history`.
    "CREATE INDEX idx_scrobbles_artist
         ON scrobbles(user_id, artist_name, track_title, played_at);",
];
