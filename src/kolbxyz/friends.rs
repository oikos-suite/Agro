//! Friends, for people who have a kolbxyz account: they are that account's, and the same everywhere.
//!
//! What somebody does here about somebody else is done over there first, and what the account makes
//! of it is then copied here ([`crate::db::kolbxyz::Friends`]). When it does not answer, nothing has
//! been done and the person is told so. What happens over there arrives as every change does, through
//! [`super::watch`].
//!
//! Being friends opens nothing by itself. What each person lets their friends see is asked of them
//! here, and never sent there.

use super::account::No;
use super::*;
use crate::db::kolbxyz::{FriendNews, HandOver};
use crate::db::social::FriendState;
use crate::ws::WsHub;
use async_graphql::Context;

/// What may be done about somebody, in the account's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Ask,
    Accept,
    /// Both have said yes already: one showed the other a code, or they were friends here before.
    Befriend,
    Remove,
    Block,
    Unblock,
}

impl Act {
    fn as_str(self) -> &'static str {
        match self {
            Act::Ask => "ask",
            Act::Accept => "accept",
            Act::Befriend => "befriend",
            Act::Remove => "remove",
            Act::Block => "block",
            Act::Unblock => "unblock",
        }
    }
}

/// Does this at the kolbxyz account, if what is between these two belongs there.
///
/// `None` when it does not, and it is for this server to do: one of them has no kolbxyz account, or
/// this server has nothing to do with one. Otherwise whether it was done.
pub async fn at_the_account(
    ctx: &Context<'_>,
    by: &str,
    act: Act,
    other: &str,
) -> async_graphql::Result<Option<bool>> {
    let Some(state) = ctx.data_opt::<AppState>() else {
        return Ok(None);
    };
    let Some(kolbxyz) = &state.kolbxyz else {
        return Ok(None);
    };
    let Some((subject, their)) = state.db.kolbxyz_pair(by, other)? else {
        return Ok(None);
    };
    match kolbxyz
        .act(state, (by, &subject), act, (other, &their))
        .await
    {
        Ok(()) => Ok(Some(true)),
        // The one refusal that is about how much this person asked for, and theirs to know.
        Err(No::Refused { code, message }) if code == "too_many_asked" => Err(message.into()),
        Err(No::Refused { .. }) => Ok(Some(false)),
        Err(no) => {
            tracing::warn!("a friend could not be looked after at the kolbxyz account: {no:?}");
            Err("The kolbxyz account does not answer, so nothing has changed. Try again.".into())
        }
    }
}

impl Kolbxyz {
    async fn act(
        &self,
        state: &AppState,
        (by, subject): (&str, &str),
        act: Act,
        (other, their): (&str, &str),
    ) -> Result<(), No> {
        // Whatever they did here before has to be known there first, or it would come after this.
        for it in state.db.friends_to_hand_over(Some((by, other)), 2)? {
            self.hand_over(state, &it).await?;
        }
        let friends = self
            .account
            .friend_act(subject, &json!({ "act": act.as_str(), "other": their }))
            .await?;
        let news = state.db.apply_kolbxyz_friends(subject, &friends)?;
        tell(&state.ws_hub, &news, Some(by));
        Ok(())
    }

    /// Tells the account of one thing that was made here. Its answer is the last word on it.
    async fn hand_over(&self, state: &AppState, it: &HandOver) -> Result<(), No> {
        let act = match it.state {
            FriendState::Accepted => Act::Befriend,
            FriendState::Pending => Act::Ask,
            FriendState::Blocked => Act::Block,
        };
        let what = json!({ "act": act.as_str(), "other": it.other_subject, "since": it.since });
        let answer = self.account.friend_act(&it.by_subject, &what).await;
        match answer {
            Ok(friends) => {
                state.db.friend_handed_over(it)?;
                let news = state.db.apply_kolbxyz_friends(&it.by_subject, &friends)?;
                tell(&state.ws_hub, &news, None);
                Ok(())
            }
            Err(No::Refused { code, .. }) => {
                tracing::info!("the kolbxyz account did not take over a friendship: {code}");
                state.db.friend_handed_over(it)?;
                state.db.kolbxyz_ask_about(&it.by_subject)?;
                Ok(())
            }
            Err(no) => Err(no),
        }
    }
}

/// Hands over what was made here between people who have both come to have a kolbxyz account.
pub(super) async fn hand_over_what_waits(
    state: &AppState,
    kolbxyz: &Kolbxyz,
    most: usize,
) -> Result<(), No> {
    if !state.db.kolbxyz_keeps_friends()? {
        return Ok(());
    }
    for it in state.db.friends_to_hand_over(None, most)? {
        match kolbxyz.hand_over(state, &it).await {
            Ok(()) => {}
            // About that person, who is asked about in the next round and is then left out of this.
            Err(No::Suspended { .. } | No::Deleted | No::Unknown) => {
                state.db.kolbxyz_ask_about(&it.by_subject)?;
            }
            Err(no) => return Err(no),
        }
    }
    Ok(())
}

/// Tells the devices of those concerned, but not of whoever did it.
///
/// A message with nobody's name in it makes a device read its lists again and say nothing.
pub(super) fn tell(hub: &WsHub, news: &[FriendNews], by: Option<&str>) {
    let send = |to: &str, message: serde_json::Value| {
        if !by.is_some_and(|by| by.eq_ignore_ascii_case(to)) {
            hub.notify_user(to, "FRIEND_REQUEST", message);
        }
    };
    for one in news {
        match one {
            FriendNews::Asked { by, of, elsewhere } => {
                send(of, json!({ "from": by }));
                if !elsewhere {
                    send(by, json!({}));
                }
            }
            FriendNews::Friends { yes, both } => {
                // Whoever used a code somebody showed them said yes to it.
                let yes = yes.as_deref().or(by);
                for one in both {
                    // Said to whoever had asked, not to whoever said yes.
                    let message = match yes {
                        Some(yes) if yes != one => json!({ "accepted_by": yes }),
                        _ => json!({}),
                    };
                    send(one, message);
                }
            }
            FriendNews::Apart { told } => told.iter().for_each(|one| send(one, json!({}))),
        }
    }
}
