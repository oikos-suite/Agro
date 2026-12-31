//! What the two rows two people may have become, as each person's lists are heard.

use super::FriendNews;
use crate::db::social::FriendState::{self, Accepted, Blocked, Pending};

/// What one person's lists say of another.
#[derive(Clone, Copy)]
pub(super) enum Says {
    Nothing,
    Friend,
    Asked,
    Asking,
    Blocked,
}

/// One person's row about another.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) state: FriendState,
    /// A request they made in another service. Whoever was asked sees it here. They do not, or
    /// asking somebody there would tell them who is here.
    pub(super) elsewhere: bool,
}

impl From<FriendState> for Row {
    fn from(state: FriendState) -> Self {
        Row {
            state,
            elsewhere: false,
        }
    }
}

/// The two rows two people may have here, by whose they are.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Pair {
    pub(super) mine: Option<Row>,
    pub(super) theirs: Option<Row>,
}

impl Pair {
    pub(super) fn are_friends(self) -> bool {
        self.states().contains(&Some(Accepted))
    }

    fn states(self) -> [Option<FriendState>; 2] {
        [self.mine, self.theirs].map(|row| row.map(|row| row.state))
    }

    /// What these rows become once `mine` has been heard.
    ///
    /// A person's lists never mention three things, which only the other's lists can end: that the
    /// other blocked them, a request the other made of them that they blocked since, and one they
    /// made in another service themselves.
    pub(super) fn after(self, says: Says) -> Pair {
        let theirs = self.theirs.map(|row| (row.state, row));
        Pair {
            mine: match says {
                Says::Friend => Some(Accepted.into()),
                Says::Asking => Some(Pending.into()),
                Says::Blocked => Some(Blocked.into()),
                Says::Nothing => self.mine.filter(|row| row.elsewhere),
                Says::Asked => None,
            },
            theirs: match (theirs, says) {
                (_, Says::Friend) => Some(Accepted.into()),
                (Some((Blocked, row)), _) => Some(row),
                (Some((Pending, row)), Says::Asked) => Some(row),
                (Some((Pending, row)), Says::Blocked) => Some(row).filter(|row| !row.elsewhere),
                // Theirs to be shown once their own lists say they made it here.
                (_, Says::Asked) => Some(Row {
                    state: Pending,
                    elsewhere: true,
                }),
                _ => None,
            },
        }
    }
}

/// What to say of it, and nothing where one of them would learn what they are not shown.
pub(super) fn what_happened(
    me: &str,
    other: &str,
    before: Pair,
    after: Pair,
) -> Option<FriendNews> {
    let both = || vec![me.to_string(), other.to_string()];
    let asked = |by: &str, of: &str, request: Option<Row>| FriendNews::Asked {
        by: by.into(),
        of: of.into(),
        elsewhere: request.is_some_and(|row| row.elsewhere),
    };
    let [i_waited, they_waited] = before.states().map(|state| state == Some(Pending));
    if after.are_friends() {
        return Some(FriendNews::Friends {
            yes: match (i_waited, they_waited) {
                (true, _) => Some(other.into()),
                (_, true) => Some(me.into()),
                _ => None,
            },
            both: both(),
        });
    }
    if before.are_friends() {
        return Some(FriendNews::Apart { told: both() });
    }
    match after.states() {
        // A request to somebody who blocked this person is for its sender alone to see.
        [Some(Pending), Some(Blocked)] => None,
        [Some(Pending), _] => (!i_waited).then(|| asked(me, other, after.mine)),
        [None, Some(Pending)] => (!they_waited).then(|| asked(other, me, after.theirs)),
        // Turned down, taken back or shut out: it is gone, and nobody says which.
        _ => {
            let unseen = |row: Option<Row>| row.is_none_or(|row| row.elsewhere);
            let told: Vec<String> = match (i_waited, they_waited) {
                (true, _) if unseen(before.mine) => vec![other.into()],
                (_, true) if unseen(before.theirs) => vec![me.into()],
                (false, false) => return None,
                _ => both(),
            };
            Some(FriendNews::Apart { told })
        }
    }
}
