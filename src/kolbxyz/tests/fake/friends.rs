//! Its friends: the rules agreed with the real one, whose own tests hold it to them.

use super::answers::{no, stands, turned_away};
use super::*;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

/// A request, or a friendship once the other has said yes.
struct Ask {
    by: String,
    of: String,
    yes: bool,
    /// Made in Agro, and not on the account's own page.
    here: bool,
}

#[derive(Default)]
pub(super) struct Between {
    asks: Vec<Ask>,
    /// Who blocked whom.
    blocks: Vec<(String, String)>,
    /// Since when the last two to come along said they were friends.
    since: Option<i64>,
    /// A kolbxyz account from before it kept friends.
    pub(super) unheard_of: bool,
}

impl Between {
    fn blocked(&self, by: &str, who: &str) -> bool {
        self.blocks.iter().any(|(b, w)| b == by && w == who)
    }

    fn part(&mut self, one: &str, two: &str) {
        self.asks
            .retain(|a| !(a.by == one && a.of == two || a.by == two && a.of == one));
    }

    fn put(&mut self, by: &str, of: &str, yes: bool, here: bool) {
        self.part(by, of);
        let (by, of) = (by.into(), of.into());
        self.asks.push(Ask { by, of, yes, here });
    }

    /// What Agro is told of one person.
    pub(super) fn lists(&self, id: &str) -> Value {
        let (mut friends, mut asked, mut asking) = (vec![], vec![], vec![]);
        for ask in self.asks.iter().filter(|a| a.by == id || a.of == id) {
            match (ask.by == id, ask.yes) {
                (true, true) => friends.push(&ask.of),
                (false, true) => friends.push(&ask.by),
                (true, false) if ask.here => asking.push(&ask.of),
                (false, false) if !self.blocked(id, &ask.by) => asked.push(&ask.by),
                _ => {}
            }
        }
        let blocks = self.blocks.iter().filter(|(by, _)| by == id);
        let blocked: Vec<&String> = blocks.map(|(_, who)| who).collect();
        json!({"friends": friends, "asked": asked, "asking": asking, "blocked": blocked})
    }

    fn act(
        &mut self,
        by: &str,
        act: &str,
        other: &str,
        here: bool,
    ) -> Result<(), (StatusCode, &'static str)> {
        let mut waiting = self.asks.iter().filter(|a| !a.yes);
        let they_asked = waiting.any(|a| a.by == other && a.of == by);
        let friends = (self.asks.iter()).any(|a| {
            a.yes && [(&a.by, &a.of), (&a.of, &a.by)].contains(&(&by.into(), &other.into()))
        });
        match act {
            "ask" if self.blocked(by, other) => {
                return Err((StatusCode::CONFLICT, "you_blocked_them"))
            }
            "ask" if they_asked => self.put(other, by, true, here),
            "ask" => {
                let before = self.asks.iter().find(|a| a.by == by && a.of == other);
                let (yes, there) = before.map_or((false, false), |a| (a.yes, a.here));
                self.put(by, other, yes, here || there);
            }
            "accept" if they_asked && !self.blocked(by, other) => self.put(other, by, true, here),
            // Twice is once.
            "accept" if friends => {}
            "accept" => return Err((StatusCode::NOT_FOUND, "no_request")),
            "befriend" if self.blocked(by, other) || self.blocked(other, by) => {}
            "befriend" => self.put(by, other, true, here),
            "remove" => self.part(by, other),
            "block" => {
                self.part(by, other);
                self.blocks.push((by.into(), other.into()));
            }
            "unblock" => self.blocks.retain(|(b, w)| !(b == by && w == other)),
            _ => return Err((StatusCode::BAD_REQUEST, "bad_request")),
        }
        Ok(())
    }
}

impl FakeAccount {
    /// Someone does this from the account's own page, or from another service.
    pub(in super::super) fn does(&self, by: &str, act: &str, other: &str) {
        let mut world = self.world.lock_recover();
        world.between.act(by, act, other, false).unwrap();
        world.changes.extend([by.into(), other.into()]);
    }

    /// The lists it would answer with, as `friends / asked / asking / blocked`.
    pub(in super::super) fn friends_of(&self, id: &str) -> String {
        let lists = self.world.lock_recover().between.lists(id);
        let list = |of: &str| -> Vec<String> {
            let ids = lists[of].as_array().unwrap().iter();
            ids.map(|id| id.as_str().unwrap().into()).collect()
        };
        ["friends", "asked", "asking", "blocked"]
            .map(|of| list(of).join(","))
            .join("/")
    }

    pub(in super::super) fn were_friends_since(&self) -> Option<i64> {
        self.world.lock_recover().between.since
    }

    pub(in super::super) fn has_never_heard_of_friends(&self, unheard_of: bool) {
        self.world.lock_recover().between.unheard_of = unheard_of;
    }
}

pub(super) async fn between(
    State(account): State<FakeAccount>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    let mut world = account.world.lock_recover();
    if let Some(refusal) = turned_away(&world, &headers, true) {
        return refusal;
    }
    let answer = stands(&world, &id);
    if answer.status() != StatusCode::OK {
        return answer;
    }
    let (act, other) = (
        body["act"].as_str().unwrap(),
        body["other"].as_str().unwrap(),
    );
    if let Err((status, code)) = world.between.act(&id, act, other, true) {
        return no(status, code);
    }
    world.between.since = body["since"].as_i64().or(world.between.since);
    world.changes.extend([id.clone(), other.to_string()]);
    Json(json!({"friends": world.between.lists(&id)})).into_response()
}
