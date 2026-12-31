//! How an account stands with the kolbxyz sign-in, for its owner and for administrators.

use crate::db::Db;
use crate::AppState;
use async_graphql::{Context, Object, SimpleObject};

use super::{caller, require_admin};

/// Where the caller stands on a server that signs in with kolbxyz.
#[derive(SimpleObject, Clone)]
pub struct KolbxyzSignIn {
    /// Whether this server hands signing in over to kolbxyz at all.
    pub enabled: bool,
    /// Where people look after their kolbxyz account, on such a server.
    pub account: Option<String>,
    /// The kolbxyz account this one belongs to, by the name it has there. Absent until linked.
    pub linked_to: Option<String>,
    /// When an account that is not linked stops being let in, as an RFC 3339 date. Absent when
    /// there is no such date, or none yet.
    pub link_by: Option<String>,
    /// Whether linking asks for the passphrase. Without one, it is done from a device that is in.
    pub has_passphrase: bool,
    /// The language chosen for that account, such as `fr`: a client speaks it, and hears here when
    /// it changes. Absent until one is chosen, and the client then goes on in the device's.
    pub language: Option<String>,
}

/// An account that belongs to a kolbxyz one, as administrators see it.
#[derive(SimpleObject, Clone)]
pub struct KolbxyzLink {
    pub username: String,
    /// What the person is called at kolbxyz.
    pub name: String,
    /// What kolbxyz says of them: `active`, `suspended`, `deleted` or `unknown`. Anything but
    /// `active` keeps the account closed here, and only kolbxyz can change it.
    pub standing: String,
}

/// Someone with a kolbxyz account, as they are to be shown.
#[derive(SimpleObject, Clone)]
pub struct KolbxyzLook {
    /// As in every other answer here: what they are filed under, and not what to call them.
    pub username: String,
    pub name: String,
    /// `fox`, `penguin`… There may be more one day: `picture` shows any of them.
    pub animal: String,
    /// Which of that animal's coats, from 0.
    pub coat: i64,
    /// `meadow`, `lavender`… There may be more one day: `colour` is that of any of them.
    pub planet: String,
    pub colour: String,
    pub picture: Option<String>,
}

/// How many people [`KolbxyzQuery::looks`] answers about at once.
const MAX_LOOKS: usize = 200;

/// The people a client is sure to show: the caller, whoever asks to be their friend, and theirs.
fn circle(db: &Db, username: &str) -> rusqlite::Result<Vec<String>> {
    let asking = db.incoming_requests(username)?.into_iter();
    let asked = db.outgoing_requests(username)?.into_iter();
    let people = asking
        .chain(asked)
        .map(|edge| edge.profile)
        .chain(db.friends(username)?)
        .map(|profile| profile.username);
    Ok(std::iter::once(username.to_string())
        .chain(people)
        .take(MAX_LOOKS)
        .collect())
}

#[derive(Default)]
pub struct KolbxyzQuery;

#[Object]
impl KolbxyzQuery {
    /// The caller's own sign-in.
    async fn kolbxyz_sign_in(&self, ctx: &Context<'_>) -> async_graphql::Result<KolbxyzSignIn> {
        let username = caller(ctx)?.username();
        let db = ctx.data::<Db>()?;
        let link_by = db
            .kolbxyz_link_by()?
            .and_then(|at| chrono::DateTime::from_timestamp(at, 0));
        let kolbxyz = ctx.data::<AppState>()?.kolbxyz.as_ref();
        Ok(KolbxyzSignIn {
            enabled: kolbxyz.is_some(),
            account: kolbxyz.map(|kolbxyz| kolbxyz.account_address().to_string()),
            linked_to: db.kolbxyz_link(username)?.map(|link| link.name),
            link_by: link_by.map(|at| at.to_rfc3339()),
            has_passphrase: db.has_usable_passphrase(username)?,
            language: db.kolbxyz_look(username)?.and_then(|p| p.language),
        })
    }

    /// How to show the people behind these usernames, or, when none are given, the caller, their
    /// friends and whoever there is a friend request with.
    ///
    /// Leaves out, without a word, whoever has no kolbxyz account and whoever the caller could not
    /// look up with `profile`. An administrator sees everybody.
    async fn looks(
        &self,
        ctx: &Context<'_>,
        usernames: Option<Vec<String>>,
    ) -> async_graphql::Result<Vec<KolbxyzLook>> {
        let authed = caller(ctx)?;
        let db = ctx.data::<Db>()?;
        let usernames = match usernames {
            Some(usernames) => usernames,
            None => circle(db, authed.username())?,
        };
        if usernames.len() > MAX_LOOKS {
            return Err(format!("At most {MAX_LOOKS} people at a time").into());
        }
        let mut looks = Vec::new();
        for username in usernames {
            let username = username.trim().to_lowercase();
            if !authed.is_admin()
                && crate::schema::social::card(db, authed.username(), &username)?.is_none()
            {
                continue;
            }
            if let Some(person) = db.kolbxyz_look(&username)? {
                looks.push(KolbxyzLook {
                    username,
                    name: person.username,
                    animal: person.look.animal,
                    coat: person.look.coat,
                    planet: person.look.planet,
                    colour: person.look.colour,
                    picture: person.picture,
                });
            }
        }
        Ok(looks)
    }

    /// Every account that is linked. Administrators only.
    async fn kolbxyz_links(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<KolbxyzLink>> {
        require_admin(ctx)?;
        let links = ctx.data::<Db>()?.kolbxyz_links()?;
        Ok(links
            .into_iter()
            .map(|(username, name, standing)| KolbxyzLink {
                username,
                name,
                standing,
            })
            .collect())
    }
}

#[derive(Default)]
pub struct KolbxyzMutation;

#[Object]
impl KolbxyzMutation {
    /// Tells the caller's kolbxyz account which language they chose here, such as `fr`, so that
    /// every kolbxyz service follows. `false` when no account took it: the choice is then this
    /// device's own.
    async fn choose_language(
        &self,
        ctx: &Context<'_>,
        language: String,
    ) -> async_graphql::Result<bool> {
        let by = caller(ctx)?.username().to_string();
        crate::kolbxyz::choose_language(ctx, &by, &language).await
    }
}
