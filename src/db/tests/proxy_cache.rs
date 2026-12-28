//! The relay's cache is given back to the disk, by age and then by size.
use crate::db::Db;

fn stored(db: &Db) -> Vec<String> {
    let conn = db.conn.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT url FROM proxy_cache ORDER BY url")
        .unwrap();
    let urls = stmt.query_map([], |row| row.get(0)).unwrap();
    urls.map(Result::unwrap).collect()
}

/// Expired answers were never served, and never deleted either.
#[test]
fn an_expired_answer_is_deleted() {
    let db = Db::new_in_memory().unwrap();
    let now = chrono::Utc::now().timestamp();
    db.set_cached_proxy("old", "{}", b"la", now - 1).unwrap();
    db.set_cached_proxy("current", "{}", b"la", now + 3600)
        .unwrap();

    assert_eq!(db.sweep_proxy_cache(1024).unwrap(), 1);

    assert_eq!(stored(&db), ["current"]);
}

#[test]
fn past_its_size_the_cache_gives_up_the_oldest_answers() {
    let db = Db::new_in_memory().unwrap();
    let now = chrono::Utc::now().timestamp();
    for (url, expires_in) in [("a", 300), ("b", 100), ("c", 200)] {
        db.set_cached_proxy(url, "", &[b'x'; 100], now + expires_in)
            .unwrap();
    }

    assert_eq!(db.sweep_proxy_cache(250).unwrap(), 1);

    assert_eq!(stored(&db), ["a", "c"], "b was the closest to expiring");
}
