//! Counting the statistics page.

use super::{bump, listed_as, parse_time, rank, Stats, DAY, HEATMAP_DAYS, SPARKLINE_DAYS};
use crate::db::Play;
use std::collections::{HashMap, HashSet};

/// Statistics being counted, one play at a time, so that a long history is never held in memory.
pub struct Tally {
    now: i64,
    stats: Stats,
    artists: HashMap<String, i64>,
    albums: HashMap<String, i64>,
    tracks: HashMap<String, i64>,
    genres: HashMap<String, i64>,
    devices: HashMap<String, i64>,
    played_days: HashSet<i64>,
    /// The name being looked up, kept so that a play of a known track allocates nothing.
    name: String,
}

impl Tally {
    pub fn new(now: i64) -> Self {
        Tally {
            now,
            stats: Stats {
                by_day: vec![0; SPARKLINE_DAYS],
                heatmap: vec![0; HEATMAP_DAYS],
                by_hour: vec![0; 24],
                ..Default::default()
            },
            artists: HashMap::new(),
            albums: HashMap::new(),
            tracks: HashMap::new(),
            genres: HashMap::new(),
            devices: HashMap::new(),
            played_days: HashSet::new(),
            name: String::new(),
        }
    }

    pub fn add(&mut self, row: Play<'_>) {
        // Local midnight is not knowable without knowing each device's timezone, so "today" means
        // the last 24 hours — which is the number a listener actually wants anyway.
        let day_ago = self.now - DAY;
        let week_ago = self.now - 7 * DAY;
        let stats = &mut self.stats;

        stats.plays_total += 1;
        let secs = row.duration_secs.max(0);
        // A row whose timestamp will not parse is counted in the totals but cannot be placed on any
        // timeline. Dropping it entirely would make the headline number disagree with the bars for
        // no reason the viewer could see.
        let at = parse_time(row.played_at);

        stats.secs_total += secs;
        if let Some(at) = at {
            stats.first_played_at = Some(stats.first_played_at.map_or(at, |first| first.min(at)));
            if at >= day_ago {
                stats.secs_today += secs;
            }
            if at >= week_ago {
                stats.secs_week += secs;
            }

            let days_ago = (self.now - at).div_euclid(DAY);
            if days_ago >= 0 {
                self.played_days.insert(days_ago);
                if (days_ago as usize) < SPARKLINE_DAYS {
                    stats.by_day[SPARKLINE_DAYS - 1 - days_ago as usize] += secs;
                }
                if (days_ago as usize) < HEATMAP_DAYS {
                    stats.heatmap[HEATMAP_DAYS - 1 - days_ago as usize] += secs;
                }
            }
            stats.by_hour[(at.rem_euclid(DAY) / 3600) as usize] += secs;
        }

        bump(&mut self.artists, row.artist_name, 1);
        listed_as(
            &mut self.name,
            row.album_name.unwrap_or("Unknown Album"),
            row.artist_name,
        );
        bump(&mut self.albums, &self.name, 1);
        listed_as(&mut self.name, row.track_title, row.artist_name);
        bump(&mut self.tracks, &self.name, 1);
        if let Some(genre) = row.genre.filter(|g| !g.trim().is_empty()) {
            bump(&mut self.genres, genre, 1);
        }
        bump(&mut self.devices, row.device_name, secs);
    }

    pub fn finish(self, top_n: usize) -> Stats {
        let mut streak = 0;
        while self.played_days.contains(&streak) {
            streak += 1;
        }
        Stats {
            top_artists: rank(self.artists.into_iter(), top_n),
            top_albums: rank(self.albums.into_iter(), top_n),
            top_tracks: rank(self.tracks.into_iter(), top_n),
            top_genres: rank(self.genres.into_iter(), top_n),
            // Every device, not a top-N: a fleet is a handful of machines and the interesting one
            // is often the least used.
            by_device: rank(self.devices.into_iter(), usize::MAX),
            streak,
            ..self.stats
        }
    }
}
