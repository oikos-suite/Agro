//! What is read from part of a history says the same as the whole history does.

use super::*;
use crate::db::feed::{events_for, FeedItem};
use crate::db::{NodeName, ScrobbleEntry, ScrobbleRow};
use crate::stats::wrapped::highlights::{compute_highlights, ReplayHighlights};
use crate::stats::wrapped::{compute_wrapped, listener_zone, period_window, AgroWrapped};
use proptest::prelude::*;

const DAY: i64 = 86_400;
const NOW: i64 = 1_798_000_000; // 23 December 2026

/// Artists and titles that share prefixes, stray spaces, and the separator the top lists use.
const ARTISTS: [&str; 6] = ["Air", " Air", "Air ", "B — C", "C", "Émilie"];
const TITLES: [&str; 6] = ["One", "A — B", "A", "Two", "Three", "Four"];
/// What a client may send in place of a time. Kept as it came: see `Db::record_scrobbles`.
const NOT_TIMES: [&str; 5] = ["", "yesterday", "2026-13-01T00:00:00Z", "2025", "~"];

fn play(title: &str, artist: &str, played_at: &str) -> ScrobbleEntry {
    ScrobbleEntry {
        track_title: title.to_string(),
        artist_name: artist.to_string(),
        album_name: Some(format!("{artist} LP")),
        genre: None,
        duration_secs: 200,
        played_at: played_at.to_string(),
        play_uid: None,
    }
}

thread_local! {
    /// One database for all of a test's histories, since making one takes longer than reading it.
    static DB: Db = Db::new_in_memory().unwrap();
}

/// `alpha` with these plays and no others, beside an account whose plays must not show up.
fn history(plays: &[ScrobbleEntry]) -> Db {
    let db = DB.with(Db::clone);
    let other = [play("One", "Air", "1999-01-01T00:00:00Z")];
    for (user, plays) in [("alpha", plays), ("beta", &other[..])] {
        db.purge_scrobbles(user, None, None).unwrap();
        db.record_scrobbles(user, "phone", None, plays).unwrap();
    }
    db
}

fn everything(db: &Db) -> Vec<ScrobbleRow> {
    db.scrobble_rows("alpha", None, None).unwrap()
}

/// A play up to three years back, written on a clock of any offset, or with no readable time.
///
/// Many are recent, for the milestones and what is on repeat, and many are around New Year, where
/// the clock a play is read on decides the recap it belongs to.
fn any_play() -> impl Strategy<Value = (&'static str, &'static str, String)> {
    const NEW_YEAR: i64 = 1_767_225_600; // 2026
    let instant = prop_oneof![
        1 => (0..3 * 365 * 24i64).prop_map(|hours| NOW - hours * 3600),
        1 => (0..20 * 24i64).prop_map(|hours| NOW - hours * 3600),
        1 => (-48..48i64).prop_map(|hours| NEW_YEAR + hours * 3600),
    ];
    let offset = prop_oneof![Just(0), Just(-1439), Just(1439), -1439..=1439i32];
    let written = (instant, offset).prop_map(|(at, offset)| {
        let zone = chrono::FixedOffset::east_opt(offset * 60).unwrap();
        let at = chrono::DateTime::from_timestamp(at, 0).unwrap();
        at.with_timezone(&zone).to_rfc3339()
    });
    let at = prop_oneof![
        20 => written,
        1 => prop::sample::select(NOT_TIMES.to_vec()).prop_map(str::to_string),
    ];
    let title = prop::sample::select(TITLES.to_vec());
    let artist = prop::sample::select(ARTISTS.to_vec());
    (title, artist, at)
}

fn reported(plays: &[(&str, &str, String)]) -> Vec<ScrobbleEntry> {
    let plays = plays.iter();
    plays
        .map(|(title, artist, at)| play(title, artist, at))
        .collect()
}

fn sorted(mut items: Vec<FeedItem>) -> Vec<String> {
    let mut lines: Vec<String> = items.drain(..).map(|item| format!("{item:?}")).collect();
    lines.sort();
    lines
}

fn whole_recap(
    rows: &[ScrobbleRow],
    year: i32,
    month: Option<i32>,
    offset: i32,
) -> (AgroWrapped, ReplayHighlights) {
    let zone = listener_zone(offset).unwrap();
    let wrapped = compute_wrapped(rows, &HashMap::new(), year, month, 5, zone);
    let mut firsts: HashMap<String, String> = HashMap::new();
    let mut dated: Vec<(i64, &ScrobbleRow)> = rows
        .iter()
        .filter_map(|row| Some((parse_time(&row.played_at)?, row)))
        .collect();
    dated.sort_by_key(|(at, _)| *at);
    for (_, row) in dated {
        firsts
            .entry(format!("{} — {}", row.track_title, row.artist_name))
            .or_insert(row.played_at.clone());
    }
    let more = compute_highlights(
        rows,
        &firsts,
        year,
        month,
        zone,
        &wrapped.top_artists,
        &wrapped.top_tracks,
    );
    (wrapped, more)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn the_first_play_is_the_one_the_whole_history_has(
        plays in prop::collection::vec(any_play(), 0..60),
        days_back in prop::option::of(0..900i64),
    ) {
        let db = history(&reported(&plays));
        let since = days_back
            .map(|days| chrono::DateTime::from_timestamp(NOW - days * DAY, 0).unwrap().to_rfc3339());
        let rows = db.scrobble_rows("alpha", None, since.as_deref()).unwrap();
        prop_assert_eq!(
            db.first_played_at("alpha", since.as_deref()).unwrap(),
            crate::stats::compute(&rows, 1, NOW).first_played_at
        );
    }

    #[test]
    fn a_friends_events_are_the_ones_the_whole_history_has(
        plays in prop::collection::vec(any_play(), 0..160),
        days in 1..20i64,
    ) {
        let db = history(&reported(&plays));
        let since = NOW - days * DAY;
        prop_assert_eq!(
            sorted(db.activity_of("alpha", since, NOW).unwrap()),
            sorted(events_for(&everything(&db), &HashMap::new(), since, NOW))
        );
    }

    #[test]
    fn a_recap_is_the_one_the_whole_history_has(
        plays in prop::collection::vec(any_play(), 0..120),
        year in prop::sample::select(vec![2025, 2026, 2026, 2024, 2027]),
        month in prop::option::of(0..=13i32),
        offset in -1080..=1080i32,
    ) {
        let db = history(&reported(&plays));
        let (wrapped, more) = whole_recap(&everything(&db), year, month, offset);

        let zone = listener_zone(offset).unwrap();
        let (since, until) = period_window(year, month).unwrap_or_default();
        let rows = db.scrobble_rows_between("alpha", since.as_deref(), until.as_deref()).unwrap();
        let past = db.plays_before("alpha", since.as_deref()).unwrap();
        let read = compute_wrapped(&rows, &past, year, month, 5, zone);
        let firsts = db.first_plays("alpha", &read.top_tracks).unwrap();
        let read_more = compute_highlights(
            &rows, &firsts, year, month, zone, &read.top_artists, &read.top_tracks,
        );
        prop_assert_eq!(format!("{read:?}"), format!("{wrapped:?}"));
        prop_assert_eq!(format!("{read_more:?}"), format!("{more:?}"));
    }

    #[test]
    fn a_taste_is_the_one_the_whole_history_has(
        plays in prop::collection::vec(any_play(), 0..120),
    ) {
        let db = history(&reported(&plays));
        let whole = crate::stats::compute(&everything(&db), 4, NOW);
        let taste = db.taste_of("alpha", 4).unwrap();
        prop_assert_eq!(taste.top_artists, whole.top_artists);
        prop_assert_eq!(taste.top_tracks, whole.top_tracks);
    }
}

/// The thousandth play is the last milestone, so nothing past it has to be counted.
#[test]
fn a_long_history_still_reaches_its_last_milestone_once() {
    let at = |ago: i64| {
        let at = chrono::DateTime::from_timestamp(NOW - ago, 0).unwrap();
        at.to_rfc3339()
    };
    let mut plays: Vec<_> = (0..999)
        .map(|i| play("One", "Air", &at(40 * DAY + i)))
        .collect();
    plays.push(play("Two", "Air", &at(3600)));
    let db = history(&plays);
    let events = db.activity_of("alpha", NOW - 14 * DAY, NOW).unwrap();
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(format!("{events:?}").contains("plays: 1000"));

    let more: Vec<_> = (0..20)
        .map(|i| play("Three", "Air", &at(50 * DAY + i)))
        .collect();
    db.record_scrobbles("alpha", "phone", None, &more).unwrap();
    assert!(db
        .activity_of("alpha", NOW - 14 * DAY, NOW)
        .unwrap()
        .is_empty());
}

/// Two registered devices can carry one name: a phone set up again keeps its name and takes a new
/// id. Each of its plays used to be read once per device of that name.
#[test]
fn a_play_counts_once_when_two_devices_share_its_name() {
    let db = history(&[play("One", "Air", "2026-12-01T10:00:00Z")]);
    for id in ["old-id", "new-id"] {
        db.upsert_node(id, "alpha", NodeName::Set("phone"), "wanda", None, None)
            .unwrap();
    }
    assert_eq!(everything(&db).len(), 1);
}

/// A device's plays may be filed under its id or its name, and either one finds both.
#[test]
fn a_device_is_found_by_its_id_and_by_its_name() {
    let db = history(&[play("One", "Air", "2026-12-01T10:00:00Z")]);
    let later = [play("Two", "Air", "2026-12-02T10:00:00Z")];
    db.record_scrobbles("alpha", "id-1", None, &later).unwrap();
    let elsewhere = [play("Three", "Air", "2026-12-03T10:00:00Z")];
    db.record_scrobbles("alpha", "desk", None, &elsewhere)
        .unwrap();
    db.upsert_node("id-1", "alpha", NodeName::Set("phone"), "wanda", None, None)
        .unwrap();
    for name in ["id-1", "phone"] {
        let rows = db.scrobble_rows("alpha", Some(name), None).unwrap();
        assert_eq!(rows.len(), 2, "{name}");
        assert!(rows.iter().all(|row| row.device_name == "phone"));
    }
    assert_eq!(
        db.scrobble_rows("alpha", Some("desk"), None).unwrap().len(),
        1
    );
}
