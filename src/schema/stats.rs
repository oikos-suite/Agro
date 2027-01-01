//! Listening stats and the yearly recap.

use crate::db::Db;
use crate::stats::wrapped::highlights::{ArtistHighlight, ReplayPlay, TrackHighlight};
use async_graphql::{Context, Object, SimpleObject};

/// The length of a recap's top lists when the client does not say, and the most it may ask for.
const DEFAULT_TOP_N: i32 = 10;
const MAX_TOP_N: i32 = 50;

/// A named total: an artist, an album, a genre, a device.
#[derive(SimpleObject, Clone)]
pub struct StatEntry {
    pub name: String,
    /// Plays for the top-N lists; seconds for the per-device breakdown.
    pub value: i64,
}

/// Listening statistics for one account, across every device that reports to it.
#[derive(SimpleObject, Clone)]
pub struct ListeningStats {
    /// The last 24 hours, not since midnight — there is no one timezone across a fleet.
    pub secs_today: i64,
    pub secs_week: i64,
    pub secs_total: i64,
    pub plays_total: i64,
    pub streak: i64,
    pub top_artists: Vec<StatEntry>,
    pub top_albums: Vec<StatEntry>,
    pub top_tracks: Vec<StatEntry>,
    pub top_genres: Vec<StatEntry>,
    /// Seconds per day for the last fourteen days, oldest first.
    pub by_day: Vec<i64>,
    /// Seconds per day for the last eight weeks, oldest first.
    pub heatmap: Vec<i64>,
    /// Seconds per hour of the day, UTC, index 0 = midnight.
    pub by_hour: Vec<i64>,
    /// Seconds per device, most-listened first.
    pub by_device: Vec<StatEntry>,
    /// When the earliest play in the period happened, Unix seconds; null when there is none.
    /// How long ALL actually is, so a client can average over it.
    pub first_played_at: Option<i64>,
}

fn to_listening_stats(stats: crate::stats::Stats) -> ListeningStats {
    ListeningStats {
        secs_today: stats.secs_today,
        secs_week: stats.secs_week,
        secs_total: stats.secs_total,
        plays_total: stats.plays_total,
        streak: stats.streak,
        top_artists: to_entries(stats.top_artists),
        top_albums: to_entries(stats.top_albums),
        top_tracks: to_entries(stats.top_tracks),
        top_genres: to_entries(stats.top_genres),
        by_day: stats.by_day,
        heatmap: stats.heatmap,
        by_hour: stats.by_hour,
        by_device: to_entries(stats.by_device),
        first_played_at: stats.first_played_at,
    }
}

fn to_entries(pairs: Vec<(String, i64)>) -> Vec<StatEntry> {
    pairs
        .into_iter()
        .map(|(name, value)| StatEntry { name, value })
        .collect()
}

#[derive(SimpleObject, Clone)]
pub struct AgroWrappedPayload {
    pub year: i32,
    pub month: Option<i32>,
    pub total_minutes: i64,
    pub total_plays: i64,
    pub top_artists: Vec<StatEntry>,
    pub top_tracks: Vec<StatEntry>,
    pub top_albums: Vec<StatEntry>,
    pub top_genres: Vec<StatEntry>,
    pub top_hour_utc: Option<i32>,
    /// The peak hour in the caller's own offset. `null` when there were no plays at all.
    pub top_hour_local: Option<i32>,
    /// The longest run of *consecutive* days with a play.
    pub longest_streak_days: i64,
    /// Days with any play at all, which is a different and usually much larger number.
    pub active_days_count: i64,
    pub new_artists_count: i64,
    /// Distinct artists in the period. `topArtists` is a top ten, so its length says nothing.
    pub total_artists: i64,
    /// Plays per calendar month, January first. Always twelve entries.
    pub by_month: Vec<i64>,
    /// Plays per hour of the caller's local day, index 0 = midnight. Always twenty-four entries.
    pub by_hour: Vec<i64>,
    /// Plays per device, most-played first. The one figure only a fleet-wide server can answer.
    pub by_device: Vec<StatEntry>,
    pub first_play: Option<String>,
    pub last_play: Option<String>,
    /// The year's very first song. See [`crate::stats::wrapped::highlights`] for this and below.
    pub first_track: Option<ReplayPlay>,
    /// The top artists, up to five, as trading cards.
    pub artist_highlights: Vec<ArtistHighlight>,
    /// Every track in `topTracks`, in the same order, with minutes, discovery and streak.
    pub track_highlights: Vec<TrackHighlight>,
    /// Distinct tracks and albums in the period.
    pub total_tracks: i64,
    pub total_albums: i64,
    /// The most-played artist of each month, January first; null for a silent month.
    pub top_artist_by_month: Vec<Option<String>>,
    /// Percentage of active days on which the number one artist was also the day's number one.
    pub top_artist_day_share: Option<i32>,
}

#[derive(Default)]
pub struct StatsQuery;

#[Object]
impl StatsQuery {
    /// The account's listening, aggregated across every device that reports to it.
    ///
    /// `period` is DAY, WEEK, MONTH, YEAR or ALL. `deviceName` narrows it to one device's plays,
    /// which is how a client answers "what did *I* listen to" while still holding the fleet total.
    async fn listening_stats(
        &self,
        ctx: &Context<'_>,
        user_id: String,
        period: Option<String>,
        device_name: Option<String>,
    ) -> async_graphql::Result<ListeningStats> {
        // Your own always; a friend's only when they have opened their statistics. This used to be
        // `authorize`, which is self-only — so `showStats` was a switch with nothing on the other
        // side of it and a friend's listening could never be read however open they set it.
        //
        // Read under the stored name, not the argument: the gate matches names in any case, but
        // plays are keyed on the exact username, so `Demo` used to pass here and then find nothing.
        let subject = crate::schema::social::require_visible(
            ctx,
            &user_id,
            crate::schema::social::Surface::Stats,
        )?;
        let db = ctx.data::<Db>()?;
        let now = chrono::Utc::now().timestamp();
        let since = crate::stats::period_start(period.as_deref().unwrap_or("ALL"), now);

        let device = device_name.as_deref().filter(|d| !d.is_empty());

        // The year list asks for this one date and nothing else, over the whole history. An index
        // has it, so nothing is counted for it.
        let only_first_play = ctx
            .field()
            .selection_set()
            .all(|field| matches!(field.name(), "firstPlayedAt" | "__typename"));
        if only_first_play && device.is_none() {
            return Ok(to_listening_stats(crate::stats::Stats {
                first_played_at: db.first_played_at(&subject.username, since.as_deref())?,
                ..Default::default()
            }));
        }

        let mut tally = crate::stats::Tally::new(now);
        db.each_play(
            &subject.username,
            device,
            (since.as_deref(), None),
            |play| {
                tally.add(play);
            },
        )?;
        Ok(to_listening_stats(tally.finish(10)))
    }

    /// Computes a private Year / Month in Review recap for the account.
    ///
    /// `utc_offset_minutes` is the listener's offset from UTC **in minutes** east of it: 60 for
    /// UTC+1, -300 for UTC-5. Anything beyond ±1080 is refused, since it is almost always an
    /// offset in seconds or milliseconds. It defaults to zero, which is what this query did before
    /// the argument existed, so an older client keeps the answer it used to get. A recap that omits
    /// it buckets by UTC hours and days — see [`crate::stats::wrapped`] for why that is wrong for
    /// everyone who does not live on the meridian.
    ///
    /// `top_n` sets the length of the top lists, ten by default and at most fifty, for the
    /// receipt that lists a top twenty.
    async fn agro_wrapped(
        &self,
        ctx: &Context<'_>,
        user_id: String,
        year: i32,
        month: Option<i32>,
        utc_offset_minutes: Option<i32>,
        top_n: Option<i32>,
    ) -> async_graphql::Result<AgroWrappedPayload> {
        // The stored name, for the same reason as in `listening_stats`.
        let subject = crate::schema::social::require_visible(
            ctx,
            &user_id,
            crate::schema::social::Surface::Stats,
        )?;
        let db = ctx.data::<Db>()?;
        crate::features::Feature::Wrapped.require(db)?;
        let zone = crate::stats::wrapped::listener_zone(utc_offset_minutes.unwrap_or(0))
            .map_err(async_graphql::Error::new)?;
        let top_n = top_n.unwrap_or(DEFAULT_TOP_N).clamp(1, MAX_TOP_N) as usize;

        // Only the period's plays are loaded. What came before it decides two things, and the
        // database answers both: which artists were already known, and when a track was found.
        let user = subject.username.as_str();
        let (rows, past) = match crate::stats::wrapped::period_window(year, month) {
            Some((since, until)) => (
                db.scrobble_rows_between(user, since.as_deref(), until.as_deref())?,
                db.plays_before(user, since.as_deref())?,
            ),
            None => Default::default(),
        };
        let wrapped =
            crate::stats::wrapped::compute_wrapped(&rows, &past, year, month, top_n, zone);
        let highlights = crate::stats::wrapped::highlights::compute_highlights(
            &rows,
            &db.first_plays(user, &wrapped.top_tracks)?,
            year,
            month,
            zone,
            &wrapped.top_artists,
            &wrapped.top_tracks,
        );
        Ok(AgroWrappedPayload {
            year: wrapped.year,
            month: wrapped.month,
            total_minutes: wrapped.total_minutes,
            total_plays: wrapped.total_plays,
            top_artists: to_entries(wrapped.top_artists),
            top_tracks: to_entries(wrapped.top_tracks),
            top_albums: to_entries(wrapped.top_albums),
            top_genres: to_entries(wrapped.top_genres),
            top_hour_utc: wrapped.top_hour_utc,
            top_hour_local: wrapped.top_hour_local,
            longest_streak_days: wrapped.longest_streak_days,
            active_days_count: wrapped.active_days_count,
            new_artists_count: wrapped.new_artists_count,
            total_artists: wrapped.total_artists,
            by_month: wrapped.by_month,
            by_hour: wrapped.by_hour,
            by_device: to_entries(wrapped.by_device),
            first_play: wrapped.first_play,
            last_play: wrapped.last_play,
            first_track: highlights.first_track,
            artist_highlights: highlights.artists,
            track_highlights: highlights.tracks,
            total_tracks: highlights.total_tracks,
            total_albums: highlights.total_albums,
            top_artist_by_month: highlights.top_artist_by_month,
            top_artist_day_share: highlights.top_artist_day_share,
        })
    }
}
