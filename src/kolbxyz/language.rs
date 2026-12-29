//! The language, for people who have a kolbxyz account: it is that account's, and the same everywhere.
//!
//! What somebody chooses here is told to the account, which tells its other services. What they
//! choose elsewhere arrives as every change does, through [`super::watch`].

use super::account::No;
use super::*;
use async_graphql::Context;

/// Tells the kolbxyz account which language somebody chose here. Answers whether it took it.
///
/// `false` when there is nowhere to keep it but on the device: they have no kolbxyz account, or it
/// does not know that language, or it is an older one that keeps none.
pub async fn choose_language(
    ctx: &Context<'_>,
    by: &str,
    language: &str,
) -> async_graphql::Result<bool> {
    let state = ctx.data::<AppState>()?;
    let Some(kolbxyz) = &state.kolbxyz else {
        return Ok(false);
    };
    let Some(link) = state.db.kolbxyz_link(by)? else {
        return Ok(false);
    };
    match kolbxyz.account.speak(&link.subject, language).await {
        Ok(()) => {
            state.db.set_kolbxyz_language(&link.subject, language)?;
            Ok(true)
        }
        Err(No::Setup(why)) => {
            tracing::info!("the kolbxyz account did not take a language: {why}");
            Ok(false)
        }
        Err(no) => {
            tracing::warn!("a language could not be told to the kolbxyz account: {no:?}");
            Err("The kolbxyz account does not answer, so nothing has changed. Try again.".into())
        }
    }
}
