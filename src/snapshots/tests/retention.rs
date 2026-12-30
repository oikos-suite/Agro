//! Which copies stay, going by their names alone.

use super::*;
use crate::snapshots::shelf::{prune_daily, prune_updates};

fn ages(home: &Home, kind: Kind, today: i64) -> Vec<i64> {
    home.copies(kind)
        .iter()
        .map(|copy| (day(today) - copy.taken).num_days())
        .collect()
}

#[test]
fn the_newest_daily_copies_stay() {
    let home = Home::new();
    let dir = home.config().dir;
    for taken in 0..10 {
        stand_in(&dir, Kind::Daily, 50, day(taken));
    }
    stand_in(&dir, Kind::BeforeUpdate, 49, day(2));
    std::fs::write(dir.join("before-the-party.db"), "").unwrap();

    prune_daily(&dir, 7, true, None, day(9)).unwrap();
    assert_eq!(ages(&home, Kind::Daily, 9), [0, 1, 2, 3, 4, 5, 6]);
    // Neither the other kind, nor a file that is not one of ours.
    assert_eq!(ages(&home, Kind::BeforeUpdate, 9), [7]);
    assert!(dir.join("before-the-party.db").exists());
}

/// Nothing changed for months, so nothing was copied: the newest is still right, and the ones
/// before it only hold what was deleted since.
#[test]
fn old_daily_copies_go_even_when_no_new_one_comes() {
    let home = Home::new();
    let dir = home.config().dir;
    for taken in 0..3 {
        stand_in(&dir, Kind::Daily, 50, day(taken));
    }
    prune_daily(&dir, 7, true, None, day(60)).unwrap();
    assert_eq!(ages(&home, Kind::Daily, 60), [58]);
    prune_daily(&dir, 7, false, None, day(60)).unwrap();
    assert!(ages(&home, Kind::Daily, 60).is_empty());
}

#[test]
fn copies_from_before_updates_are_two_and_not_for_ever() {
    let home = Home::new();
    let dir = home.config().dir;
    for (version, taken) in [(47, 0), (48, 1), (49, 2), (49, 3)] {
        stand_in(&dir, Kind::BeforeUpdate, version, day(taken));
    }
    for taken in 0..4 {
        stand_in(&dir, Kind::Daily, 50, day(taken));
    }
    prune_updates(&dir, day(4)).unwrap();
    let left = home.copies(Kind::BeforeUpdate);
    let left: Vec<_> = left.iter().map(|copy| (copy.version, copy.taken)).collect();
    assert_eq!(left, [(49, day(3)), (48, day(1))]);
    assert_eq!(home.copies(Kind::Daily).len(), 4);

    prune_updates(&dir, day(16)).unwrap();
    assert_eq!(home.copies(Kind::BeforeUpdate).len(), 1);
    prune_updates(&dir, day(18)).unwrap();
    assert!(home.copies(Kind::BeforeUpdate).is_empty());
}
