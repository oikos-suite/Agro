use super::*;
use crate::stats::wrapped::{compute_wrapped, listener_zone};

fn row(artist: &str, title: &str, played_at: &str) -> ScrobbleRow {
    ScrobbleRow {
        track_title: title.to_string(),
        artist_name: artist.to_string(),
        album_name: Some(format!("{artist} LP")),
        genre: None,
        duration_secs: 240,
        device_name: "phone".to_string(),
        played_at: played_at.to_string(),
    }
}

fn highlights(rows: &[ScrobbleRow], offset_minutes: i32) -> ReplayHighlights {
    let zone = listener_zone(offset_minutes).expect("a real offset");
    let wrapped = compute_wrapped(rows, &HashMap::new(), 2026, None, 10, zone);
    // Every history below is written oldest first, so a track's first row is its first play.
    let mut first_plays = HashMap::new();
    for row in rows {
        first_plays
            .entry(format!("{} — {}", row.track_title, row.artist_name))
            .or_insert(row.played_at.clone());
    }
    compute_highlights(
        rows,
        &first_plays,
        2026,
        None,
        zone,
        &wrapped.top_artists,
        &wrapped.top_tracks,
    )
}

#[test]
fn the_first_track_is_the_first_of_the_year_on_the_listener_clock() {
    let rows = [
        // 23:30 on 31 December in UTC+1 is 2025 there, though 2026 would be wrong in UTC too.
        row("Old", "Last of 2025", "2025-12-31T22:30:00+00:00"),
        row("Justice", "Neon", "2026-01-01T00:14:00+01:00"),
        row("Justice", "Generator", "2026-03-01T12:00:00+01:00"),
    ];
    let first = highlights(&rows, 60).first_track.expect("a first track");
    assert_eq!(first.title, "Neon");
    assert_eq!(first.played_at, "2026-01-01T00:14:00+01:00");
}

#[test]
fn each_top_artist_card_has_minutes_its_top_track_and_peak_month() {
    let rows = [
        row("Justice", "Neon", "2026-01-02T10:00:00+00:00"),
        row("Justice", "Neon", "2026-06-02T10:00:00+00:00"),
        row("Justice", "Neon", "2026-06-03T10:00:00+00:00"),
        row("Justice", "Genesis", "2026-06-04T10:00:00+00:00"),
        row("Clara", "Le reste", "2026-02-01T10:00:00+00:00"),
    ];
    let cards = highlights(&rows, 0).artists;
    assert_eq!(cards.len(), 2);
    let justice = &cards[0];
    assert_eq!(justice.name, "Justice");
    assert_eq!(justice.plays, 4);
    assert_eq!(justice.minutes, 16);
    assert_eq!(justice.top_track, "Neon");
    assert_eq!(justice.peak_month, 6);
    assert_eq!(justice.first_play, "2026-01-02T10:00:00+00:00");
}

#[test]
fn a_track_is_discovered_when_first_heard_ever_and_its_streak_counts_days_in_the_year() {
    let rows = [
        row("Justice", "Neon", "2024-05-01T10:00:00+00:00"),
        row("Justice", "Neon", "2026-03-12T10:00:00+00:00"),
        row("Justice", "Neon", "2026-03-13T10:00:00+00:00"),
        row("Justice", "Neon", "2026-03-14T10:00:00+00:00"),
        row("Justice", "Neon", "2026-04-01T10:00:00+00:00"),
    ];
    let story = &highlights(&rows, 0).tracks[0];
    assert_eq!(
        (story.title.as_str(), story.artist.as_str()),
        ("Neon", "Justice")
    );
    assert_eq!(story.plays, 4, "only this year's plays");
    assert_eq!(story.discovered, "2024-05-01T10:00:00+00:00");
    assert_eq!(story.longest_streak_days, 3);
}

#[test]
fn a_title_containing_the_separator_keeps_it() {
    let rows = [row("Air", "Sunset — Reprise", "2026-01-01T10:00:00+00:00")];
    let story = &highlights(&rows, 0).tracks[0];
    assert_eq!(story.title, "Sunset — Reprise");
    assert_eq!(story.artist, "Air");
}

#[test]
fn months_have_their_leader_and_silent_months_have_none() {
    let rows = [
        row("A", "x", "2026-01-01T10:00:00+00:00"),
        row("B", "y", "2026-01-02T10:00:00+00:00"),
        row("B", "y", "2026-01-03T10:00:00+00:00"),
        row("A", "x", "2026-03-01T10:00:00+00:00"),
    ];
    let months = highlights(&rows, 0).top_artist_by_month;
    assert_eq!(months.len(), 12);
    assert_eq!(months[0].as_deref(), Some("B"));
    assert_eq!(months[1], None);
    assert_eq!(months[2].as_deref(), Some("A"));
}

#[test]
fn day_share_counts_days_the_number_one_also_led() {
    let rows = [
        row("A", "x", "2026-01-01T10:00:00+00:00"),
        row("A", "x", "2026-01-01T11:00:00+00:00"),
        row("A", "x", "2026-01-02T10:00:00+00:00"),
        row("B", "y", "2026-01-03T10:00:00+00:00"),
        row("B", "y", "2026-01-04T10:00:00+00:00"),
    ];
    let h = highlights(&rows, 0);
    assert_eq!(h.top_artist_day_share, Some(50), "A led two of four days");
    assert_eq!(h.total_tracks, 2);
    assert_eq!(h.total_albums, 2);
}

#[test]
fn an_empty_year_has_no_highlights() {
    let h = highlights(&[row("A", "x", "2025-01-01T10:00:00+00:00")], 0);
    assert!(h.first_track.is_none());
    assert!(h.artists.is_empty() && h.tracks.is_empty());
    assert_eq!(h.top_artist_day_share, None);
}
