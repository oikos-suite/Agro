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
];
