//! The daily copy: when it is made, what is in it, and what a deleted account takes with it.

use super::*;
use crate::audit::{Event, Record};
use crate::snapshots::daily::pass;

struct Server {
    home: Home,
    db: Db,
}

impl Server {
    fn new() -> Self {
        let home = Home::new();
        let db = Db::new(home.database()).unwrap();
        Server { home, db }
    }

    fn with_account() -> Self {
        let server = Server::new();
        add_account(&server.db, "alpha");
        server
    }

    fn pass(&self, now: DateTime<Utc>) {
        pass(&self.db, &self.home.database(), &self.home.config(), now).unwrap();
    }

    /// Something for the next copy to have.
    fn change(&self) {
        self.db.record_event(Event::TokenMinted, Record::new());
    }

    fn taken(&self) -> Vec<DateTime<Utc>> {
        let copies = self.home.copies(Kind::Daily);
        copies.iter().map(|copy| copy.taken).collect()
    }
}

/// Whether the database at `path` knows somebody by this name.
fn knows(path: &Path, name: &str) -> bool {
    let conn = Connection::open(path).unwrap();
    let sql = "SELECT EXISTS (SELECT 1 FROM users WHERE username = ?1)";
    conn.query_row(sql, [name], |row| row.get(0)).unwrap()
}

#[test]
fn one_a_day_while_things_change() {
    let server = Server::with_account();
    server.pass(day(0));
    assert_eq!(server.taken(), [day(0)]);
    assert!(knows(&server.home.copies(Kind::Daily)[0].path, "alpha"));

    // An hour later, or after a restart, there is a recent one.
    server.change();
    server.pass(day(0) + Duration::hours(1));
    assert_eq!(server.taken(), [day(0)]);

    server.pass(day(1));
    assert_eq!(server.taken(), [day(1), day(0)]);
    // Nothing was written since.
    server.pass(day(2));
    assert_eq!(server.taken(), [day(1), day(0)]);

    for days in 3..12 {
        server.change();
        server.pass(day(days));
    }
    let last_seven: Vec<_> = (5..12).rev().map(day).collect();
    assert_eq!(server.taken(), last_seven);
}

#[test]
fn a_server_nobody_uses_yet_has_no_copies() {
    let server = Server::new();
    server.pass(day(0));
    assert!(server.home.files().is_empty());
}

#[test]
fn a_write_that_is_not_committed_neither_waits_nor_shows() {
    let server = Server::with_account();
    let conn = server.db.conn.lock().unwrap();
    conn.execute_batch("BEGIN IMMEDIATE; UPDATE users SET username = 'renamed'")
        .unwrap();

    let shared = server.db.clone();
    let (database, config) = (server.home.database(), server.home.config());
    // With the server's own connection held, and in the middle of a write.
    std::thread::spawn(move || pass(&shared, &database, &config, day(0)).unwrap())
        .join()
        .unwrap();
    conn.execute_batch("COMMIT").unwrap();
    assert!(knows(&server.home.copies(Kind::Daily)[0].path, "alpha"));
}

#[test]
fn a_deleted_account_leaves_the_daily_copies() {
    let server = Server::with_account();
    add_account(&server.db, "beta");
    let now = Utc::now();
    for days in [3, 2, 1] {
        server.change();
        server.pass(now - Duration::days(days));
    }
    let update = Kind::BeforeUpdate;
    stand_in(
        &server.home.config().dir,
        update,
        OLD,
        now - Duration::days(1),
    );

    assert!(server.db.delete_user("beta").unwrap());
    let record = Record::new().detail("removed account beta");
    server.db.record_event(Event::AccountDeleted, record);
    let next_pass = now + Duration::hours(1);
    server.pass(next_pass);

    let copies = server.home.copies(Kind::Daily);
    assert_eq!(copies.len(), 1);
    assert!(knows(&copies[0].path, "alpha"));
    assert!(!knows(&copies[0].path, "beta"));
    // Nor anywhere in the file, such as the space its rows took.
    let bytes = std::fs::read(&copies[0].path).unwrap();
    assert_eq!(server.db.security_events(None, 1).unwrap().len(), 1);
    let mentions = bytes.windows(4).filter(|four| *four == b"beta").count();
    assert_eq!(mentions, 1, "only the administrator's own record of it");
    assert_eq!(server.home.copies(update).len(), 1);

    // Once is enough.
    server.pass(next_pass + Duration::hours(1));
    assert_eq!(server.taken().len(), 1);
}

#[test]
fn the_last_account_takes_every_daily_copy_along() {
    let server = Server::with_account();
    server.pass(Utc::now() - Duration::days(1));
    server.db.delete_user("alpha").unwrap();
    server.db.record_event(Event::AccountDeleted, Record::new());
    server.pass(Utc::now());
    assert!(server.taken().is_empty());
}

#[test]
fn switched_off_none_is_made_and_the_old_ones_run_out() {
    let server = Server::with_account();
    server.pass(day(0));
    server
        .db
        .set_plugin_enabled("database-copies", false)
        .unwrap();
    server.pass(day(1));
    assert_eq!(server.taken(), [day(0)]);
    server.pass(day(8));
    assert!(server.taken().is_empty());

    let none = Config {
        keep: 0,
        ..server.home.config()
    };
    server
        .db
        .set_plugin_enabled("database-copies", true)
        .unwrap();
    pass(&server.db, &server.home.database(), &none, day(9)).unwrap();
    assert!(server.taken().is_empty());
}

#[test]
fn what_an_interrupted_run_left_is_removed() {
    let server = Server::with_account();
    server.pass(day(0));
    let dir = server.home.config().dir;
    for leftover in ["agro-copy.partial", "agro-copy.partial-journal"] {
        std::fs::write(dir.join(leftover), "half a database").unwrap();
    }
    server.pass(day(0) + Duration::hours(1));
    assert_eq!(server.home.files().len(), 1, "{:?}", server.home.files());

    std::fs::write(dir.join("agro-copy.partial"), "half a database").unwrap();
    server.change();
    server.pass(day(1));
    assert_eq!(server.taken(), [day(1), day(0)]);
    assert_eq!(server.home.files().len(), 2, "{:?}", server.home.files());
}

/// If it failed because the database is damaged, the older copies are all there is.
#[test]
fn a_copy_that_fails_costs_none_of_the_others() {
    let server = Server::with_account();
    server.pass(day(0));
    let damaged = server.home.0.join("damaged.db");
    std::fs::write(&damaged, vec![7; 8192]).unwrap();
    assert!(pass(&server.db, &damaged, &server.home.config(), day(30)).is_err());
    assert_eq!(server.taken(), [day(0)]);
    assert_eq!(server.home.files().len(), 1);
}

#[cfg(unix)]
#[test]
fn only_the_owner_reads_them() {
    use std::os::unix::fs::PermissionsExt;
    let server = Server::with_account();
    server.pass(day(0));
    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&server.home.config().dir), 0o700);
    assert_eq!(mode(&server.home.copies(Kind::Daily)[0].path), 0o600);
}
