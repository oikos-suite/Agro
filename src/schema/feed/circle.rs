//! Computing the circle recap: anthem, trendsetter and taste matrix.

use super::*;
use crate::db::feed::FeedEvent;
use crate::schema::StatEntry;
use std::collections::HashMap;

pub(super) fn to_feed_payload(item: crate::db::feed::FeedItem) -> FeedItemPayload {
    let (kind, summary, artist, title, count) = match &item.event {
        FeedEvent::Milestone { artist, plays } => (
            "MILESTONE",
            format!("{} reached {plays} plays of {artist}", item.username),
            artist.clone(),
            None,
            *plays,
        ),
        FeedEvent::OnRepeat {
            title,
            artist,
            plays,
        } => (
            "ON_REPEAT",
            format!(
                "{} has played {title} by {artist} {plays} times today",
                item.username
            ),
            artist.clone(),
            Some(title.clone()),
            *plays,
        ),
        FeedEvent::NewFavourite { artist, tracks } => (
            "NEW_FAVOURITE",
            format!(
                "{} is getting into {artist} — {tracks} tracks so far",
                item.username
            ),
            artist.clone(),
            None,
            *tracks,
        ),
    };

    FeedItemPayload {
        username: item.username,
        at: item.at,
        kind: kind.to_string(),
        summary,
        artist,
        title,
        count,
    }
}

/// The one track the circle played most, and who was responsible.
pub(super) fn anthem(circle: &[Heard], tracks: &[(String, i64)]) -> Option<AnthemPayload> {
    let (name, plays) = tracks.first()?;

    let mut by_member: Vec<StatEntry> = circle
        .iter()
        .map(|heard| StatEntry {
            name: heard.member.clone(),
            value: heard.tracks.get(name).map_or(0, |plays| plays.count),
        })
        .filter(|entry| entry.value > 0)
        .collect();
    by_member.sort_by(|a, b| b.value.cmp(&a.value).then_with(|| a.name.cmp(&b.name)));

    // The key is "Title — Artist"; split it back apart so a client does not have to.
    let (title, artist) = match name.split_once(" — ") {
        Some((title, artist)) => (title.to_string(), artist.to_string()),
        None => (name.clone(), String::new()),
    };

    Some(AnthemPayload {
        title,
        artist,
        plays: *plays,
        by_member,
    })
}

/// Who in the circle tends to get to things first.
///
/// For each of the circle's top tracks, the member whose earliest play precedes everyone else's
/// wins it; whoever wins most is the trendsetter. A track only one person played counts — being
/// alone in liking something early is still being early.
///
/// A track where the earliest plays are simultaneous is awarded to nobody. This used to break the
/// tie by username, which was harmless when play times were exact and a tie meant the same second.
/// Play times are now stored to the hour (see `Db::record_scrobbles`), so a tie means "both of them
/// some time that hour" and is the common case rather than a freak one — and breaking it
/// alphabetically would hand a real, displayed credit to whoever is nearer the start of the
/// alphabet, every time. There is no answer in the data, so the honest output is no winner for
/// that track rather than a confident wrong one.
pub(super) fn trendsetter(
    circle: &[Heard],
    tracks: &[(String, i64)],
) -> Option<TrendsetterPayload> {
    let mut wins: HashMap<&str, Vec<String>> = HashMap::new();

    for (name, _) in tracks {
        let mut earliest: Option<(&str, i64)> = None;
        let mut tied = false;
        for heard in circle {
            let member = &heard.member;
            let Some(at) = heard.tracks.get(name).and_then(|plays| plays.first) else {
                continue;
            };
            match earliest {
                None => earliest = Some((member.as_str(), at)),
                Some((_, held_at)) if at < held_at => {
                    earliest = Some((member.as_str(), at));
                    tied = false;
                }
                Some((_, held_at)) if at == held_at => tied = true,
                Some(_) => {}
            }
        }
        if let Some((member, _)) = earliest {
            if !tied {
                wins.entry(member).or_default().push(name.clone());
            }
        }
    }

    let (username, examples) = wins
        .into_iter()
        .max_by(|a, b| a.1.len().cmp(&b.1.len()).then_with(|| b.0.cmp(a.0)))?;

    Some(TrendsetterPayload {
        username: username.to_string(),
        firsts: examples.len() as i64,
        examples: examples.into_iter().take(3).collect(),
    })
}

/// Every pair's taste-match score, computed once per pair.
///
/// Reuses `schema::social::taste_match` rather than scoring again here. Two overlap rules that were
/// meant to be the same rule is exactly the kind of thing that drifts.
pub(super) fn matrix(circle: &[Heard]) -> Vec<TasteMatrixEntry> {
    let mut entries = Vec::new();
    for (i, a) in circle.iter().enumerate() {
        for b in circle.iter().skip(i + 1) {
            entries.push(TasteMatrixEntry {
                a: a.member.clone(),
                b: b.member.clone(),
                score: crate::schema::social::taste_match(&a.taste, &b.taste).score,
            });
        }
    }
    entries.sort_by(|x, y| y.score.cmp(&x.score).then_with(|| x.a.cmp(&y.a)));
    entries
}
