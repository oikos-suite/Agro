//! Things that wait for somebody, briefly, under a secret only they were given.

use crate::credentials::hash_token;
use crate::lock::LockExt;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// More than this many waiting at once is not people. The oldest make room.
const MOST: usize = 4096;

pub(super) struct Pending<T> {
    ttl: Duration,
    /// By the hash of the secret, so that nothing usable sits in memory.
    waiting: Mutex<HashMap<String, (Instant, T)>>,
    /// What was pushed out before anyone came for it, for [`Self::take_abandoned`].
    dropped: Mutex<Vec<T>>,
}

impl<T> Pending<T> {
    pub(super) fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            waiting: Mutex::default(),
            dropped: Mutex::default(),
        }
    }

    pub(super) fn put(&self, secret: &str, value: T) {
        let mut waiting = self.waiting.lock_recover();
        let mut gone = Vec::new();
        if waiting.len() >= MOST {
            let oldest = waiting
                .iter()
                .min_by_key(|(_, (since, _))| *since)
                .map(|(key, _)| key.clone());
            gone.extend(oldest.and_then(|key| waiting.remove(&key)));
        }
        gone.extend(waiting.insert(hash_token(secret), (Instant::now(), value)));
        drop(waiting);
        self.dropped
            .lock_recover()
            .extend(gone.into_iter().map(|(_, value)| value));
    }

    /// Takes what waits under `secret`. Once: it is gone afterwards, whatever becomes of it.
    pub(super) fn take(&self, secret: &str) -> Option<T> {
        let (since, value) = self.waiting.lock_recover().remove(&hash_token(secret))?;
        if since.elapsed() < self.ttl {
            return Some(value);
        }
        self.dropped.lock_recover().push(value);
        None
    }

    /// Looks at what waits under `secret` and leaves it there.
    pub(super) fn look<R>(&self, secret: &str, with: impl FnOnce(&T) -> R) -> Option<R> {
        let waiting = self.waiting.lock_recover();
        let (since, value) = waiting.get(&hash_token(secret))?;
        (since.elapsed() < self.ttl).then(|| with(value))
    }

    /// Everything nobody came for in time, so that what it held can be let go of properly.
    pub(super) fn take_abandoned(&self) -> Vec<T> {
        let mut waiting = self.waiting.lock_recover();
        let late: Vec<String> = waiting
            .iter()
            .filter(|(_, (since, _))| since.elapsed() >= self.ttl)
            .map(|(key, _)| key.clone())
            .collect();
        let mut gone: Vec<T> = late
            .iter()
            .filter_map(|key| waiting.remove(key))
            .map(|(_, value)| value)
            .collect();
        drop(waiting);
        gone.append(&mut self.dropped.lock_recover());
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_is_taken_once_and_only_with_its_secret() {
        let pending = Pending::new(Duration::from_secs(60));
        pending.put("secret", 1);
        assert_eq!(pending.take("another"), None);
        assert_eq!(pending.look("secret", |n| *n), Some(1));
        assert_eq!(pending.take("secret"), Some(1));
        assert_eq!(pending.take("secret"), None);
        assert!(pending.take_abandoned().is_empty());
    }

    #[test]
    fn what_nobody_came_for_can_be_let_go_of() {
        let pending = Pending::new(Duration::ZERO);
        pending.put("late", 1);
        pending.put("later", 2);
        assert_eq!(pending.look("late", |n| *n), None);
        assert_eq!(pending.take("late"), None, "taken after its time");
        let mut gone = pending.take_abandoned();
        gone.sort_unstable();
        assert_eq!(gone, vec![1, 2]);
        assert!(pending.take_abandoned().is_empty());
    }

    #[test]
    fn a_flood_pushes_out_the_oldest_and_never_grows() {
        let pending = Pending::new(Duration::from_secs(60));
        for n in 0..=MOST {
            pending.put(&n.to_string(), n);
        }
        assert_eq!(pending.waiting.lock_recover().len(), MOST);
        assert_eq!(pending.take("0"), None);
        assert_eq!(pending.take_abandoned(), vec![0]);
        assert_eq!(pending.take(&MOST.to_string()), Some(MOST));
    }
}
