//! What an account nobody has vouched for yet may use.
//!
//! Anyone with a kolbxyz account can make one here, so a new account gets enough of everything to
//! use Agro and not enough to be worth making for something else. Three things cost this server or
//! speak in its name: the relay's bandwidth, the proxy's requests to the outside, and links on its
//! domain. An administrator lifts the limits with one click. Time never does: an account that
//! earned it by waiting would be worth creating in advance.

use crate::db::identity::{Account, Trust};
use crate::db::Db;
use crate::schema::{caller, forbidden};

/// Requests a new account may send through the proxy per five minutes: the lyrics of twenty tracks.
pub const NEW_PROXY_REQUESTS: usize = 60;

/// Gigabytes a day through the relay, unless `AGRO_NEW_RELAY_DAILY_GB` says otherwise: two or three
/// lossless albums.
pub const NEW_RELAY_DAILY_GB: u64 = 1;

/// Links to the outside that work at the same time.
const NEW_LINKS: usize = 20;

impl Account {
    pub fn is_new(&self) -> bool {
        self.trust == Trust::New && !self.is_admin()
    }
}

/// Refuses one more link to a new account that has as many as it may.
pub fn room_for_a_link(ctx: &async_graphql::Context<'_>) -> async_graphql::Result<()> {
    let account = &caller(ctx)?.account;
    if !account.is_new() {
        return Ok(());
    }
    let now = chrono::Utc::now().timestamp();
    let live = ctx
        .data::<Db>()?
        .list_links(&account.username)?
        .into_iter()
        .filter(|link| link.expires_at.is_none_or(|at| at > now))
        .count();
    if live < NEW_LINKS {
        return Ok(());
    }
    Err(forbidden(
        "a new account may have 20 links at a time; delete one, or ask the administrator",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::AuthedUser;
    use crate::db::identity::{AccountState, Role};

    async fn share(state: &crate::AppState, username: &str, n: usize) -> bool {
        let schema = crate::app_schema::build(state, state.setup_token.clone());
        let document = format!(
            r#"mutation {{ createShortLink(userId: "{username}",
                                           targetUrl: "https://music.example/{n}") }}"#
        );
        let user = AuthedUser {
            account: state.db.account(username).unwrap().unwrap(),
            device_label: String::new(),
            token_hash: String::new(),
        };
        let request = async_graphql::Request::new(document).data(user);
        schema.execute(request).await.errors.is_empty()
    }

    #[tokio::test]
    async fn a_new_account_has_twenty_links_at_a_time() {
        let db = Db::new_in_memory().unwrap();
        for name in ["newcomer", "regular"] {
            db.create_account(name, "open sesame", Role::Member, AccountState::Active)
                .unwrap();
        }
        db.set_account_trust("newcomer", Trust::New).unwrap();
        let state = crate::login::tests::test_state(db.clone());
        for n in 0..NEW_LINKS {
            assert!(share(&state, "newcomer", n).await, "link {n}");
            assert!(share(&state, "regular", n).await, "link {n}");
        }
        assert!(!share(&state, "newcomer", NEW_LINKS).await);
        assert!(share(&state, "regular", NEW_LINKS).await);
        assert!(
            share(&state, "newcomer", 0).await,
            "sharing the same thing again makes no new link"
        );

        db.set_account_trust("newcomer", Trust::Trusted).unwrap();
        assert!(share(&state, "newcomer", NEW_LINKS).await);
    }
}
