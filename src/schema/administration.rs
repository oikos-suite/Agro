//! What an administrator decides about somebody else's account.
//!
//! All of it asks for more than an administrator's token. See [`require_present_admin`].

use crate::auth::AuthedUser;
use crate::db::identity::{AccountState, Trust};
use crate::db::Db;
use crate::ws::WsHub;
use async_graphql::{Context, Object};
use std::sync::Arc;

use super::accounts::{account_payload, AccountPayload};
use super::{forbidden, normalise_username, require_present_admin};

#[derive(Default)]
pub struct AdministrationMutation;

#[Object]
impl AdministrationMutation {
    /// Approves, suspends or restores an account.
    async fn set_account_state(
        &self,
        ctx: &Context<'_>,
        username: String,
        state: String,
    ) -> async_graphql::Result<AccountPayload> {
        let admin = require_present_admin(ctx)?;
        let db = ctx.data::<Db>()?;
        let target = normalise_username(&username)?;
        let next = AccountState::parse(&state);

        // An admin who suspends themselves locks the deployment out of its own controls, and
        // nothing else can restore them.
        if target.eq_ignore_ascii_case(admin.username()) && !next.is_active() {
            return Err(forbidden(
                "an administrator cannot deactivate their own account",
            ));
        }
        if !db.set_account_state(&target, next)? {
            return Err("No such account".into());
        }
        ctx.data::<Arc<WsHub>>()?.recheck_credentials();
        db.record_event(
            crate::audit::Event::AccountStateChanged,
            crate::audit::Record::new().user(&target).detail(format!(
                "set to {} by {}",
                next.as_str(),
                admin.username()
            )),
        );
        Ok(db
            .account(&target)?
            .as_ref()
            .map(account_payload)
            .expect("just updated"))
    }

    /// Sets how much spool a guest may occupy, in bytes. `0` means unlimited.
    async fn set_account_quota(
        &self,
        ctx: &Context<'_>,
        username: String,
        quota_bytes: i64,
    ) -> async_graphql::Result<AccountPayload> {
        let admin = require_present_admin(ctx)?;
        let db = ctx.data::<Db>()?;
        let target = normalise_username(&username)?;
        if !db.set_account_quota(&target, quota_bytes)? {
            return Err("No such account".into());
        }
        record_limit(db, admin, &target, format!("quota {quota_bytes} bytes"));
        Ok(db
            .account(&target)?
            .as_ref()
            .map(account_payload)
            .expect("just updated"))
    }

    /// Allows or disallows a user from permanently saving music into the server's archive.
    async fn set_can_archive(
        &self,
        ctx: &Context<'_>,
        username: String,
        can_archive: bool,
    ) -> async_graphql::Result<AccountPayload> {
        let admin = require_present_admin(ctx)?;
        let db = ctx.data::<Db>()?;
        let target = normalise_username(&username)?;
        if !db.set_can_archive(&target, can_archive)? {
            return Err("No such account".into());
        }
        record_limit(db, admin, &target, format!("may archive: {can_archive}"));
        Ok(db
            .account(&target)?
            .as_ref()
            .map(account_payload)
            .expect("just updated"))
    }

    /// Sets how much of the relay, the proxy and public links an account may use: `new` or
    /// `trusted`. Accounts people make for themselves through kolbxyz start as `new`.
    async fn set_account_trust(
        &self,
        ctx: &Context<'_>,
        username: String,
        trust: String,
    ) -> async_graphql::Result<AccountPayload> {
        let admin = require_present_admin(ctx)?;
        let db = ctx.data::<Db>()?;
        let target = normalise_username(&username)?;
        let trust = Trust::parse(&trust);
        if !db.set_account_trust(&target, trust)? {
            return Err("No such account".into());
        }
        record_limit(db, admin, &target, format!("trust {}", trust.as_str()));
        Ok(db
            .account(&target)?
            .as_ref()
            .map(account_payload)
            .expect("just updated"))
    }
}

fn record_limit(db: &Db, admin: &AuthedUser, target: &str, change: String) {
    db.record_event(
        crate::audit::Event::AccountLimitsChanged,
        crate::audit::Record::new()
            .user(target)
            .detail(format!("{change}, by {}", admin.username())),
    );
}
