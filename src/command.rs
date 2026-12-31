//! What an operator can ask for on the server itself, for when the dashboard is out of reach.
//!
//! Both of these open an account, so neither has an address: whoever can type them already reads
//! the database.
//!
//! - `agro admin-link [username]` — signs a browser in as an administrator for an hour, without
//!   kolbxyz.
//! - `agro unlink-kolbxyz <username>` — gives an account back to its passphrase, for someone who
//!   lost their kolbxyz account.

use crate::db::Db;

/// Does what the arguments ask, if they ask for one of these. What to print, or why it failed.
pub fn run(db: &Db, arguments: &[String]) -> Option<Result<String, String>> {
    let mut words = arguments.iter().map(String::as_str);
    let (command, username) = (words.next()?, words.next());
    let answer = match command {
        "admin-link" => admin_link(db, username),
        "unlink-kolbxyz" => unlink(db, username),
        _ => return None,
    };
    Some(answer.map_err(|error| format!("agro {command}: {error}")))
}

type Answer = Result<String, Box<dyn std::error::Error>>;

fn admin_link(db: &Db, username: Option<&str>) -> Answer {
    let accounts = db.list_accounts()?;
    let admin = accounts
        .iter()
        .filter(|account| account.is_admin())
        .find(|account| username.is_none_or(|name| account.username.eq_ignore_ascii_case(name)))
        .ok_or("no such administrator on this server")?;
    let token = db
        .mint_rescue_token(&admin.username)?
        .ok_or("no such administrator on this server")?;
    db.record_event(
        crate::audit::Event::TokenMinted,
        crate::audit::Record::new()
            .user(&admin.username)
            .device("admin-link")
            .detail("asked for on the server itself"),
    );
    // In the fragment, which a browser sends to nobody, and which the dashboard clears once read.
    Ok(format!(
        "This link signs a browser in as {0} for one hour. Whoever has it is {0}: do not share it.\
         \n\n    {1}/#token={2}&username={0}\n",
        admin.username,
        crate::auth::dashboard_url(),
        urlencoding::encode(&token),
    ))
}

fn unlink(db: &Db, username: Option<&str>) -> Answer {
    let username = username.ok_or("say whose account: agro unlink-kolbxyz <username>")?;
    if !db.unlink_kolbxyz(username)? {
        return Err("that account is not linked to kolbxyz".into());
    }
    db.record_event(
        crate::audit::Event::IdentityUnlinked,
        crate::audit::Record::new()
            .user(username)
            .detail("asked for on the server itself"),
    );
    let passphrase = if db.has_usable_passphrase(username)? {
        "Its passphrase is the one it had before.".to_string()
    } else {
        let fresh = db.reset_passphrase(username)?;
        format!("It had no passphrase. This one is shown once:\n\n    {fresh}\n")
    };
    Ok(format!(
        "{username} is no longer linked to a kolbxyz account. {passphrase}\n\
         Where this server signs in with kolbxyz, it brings all of it back: sign in with \
         kolbxyz, then \"Yes, bring my things over\"."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::identity::{AccountState, Role};
    use crate::db::kolbxyz::Person;

    fn db() -> Db {
        let db = Db::new_in_memory().unwrap();
        for (name, role) in [("alpha", Role::Admin), ("beta", Role::Member)] {
            db.create_account(name, "open sesame", role, AccountState::Active)
                .unwrap();
        }
        db
    }

    fn type_in(db: &Db, line: &str) -> Option<Result<String, String>> {
        let words: Vec<String> = line.split(' ').map(str::to_string).collect();
        run(db, &words)
    }

    #[test]
    fn anything_else_starts_the_server() {
        let db = db();
        assert!(type_in(&db, "reindex-covers").is_none());
        assert!(run(&db, &[]).is_none());
    }

    #[test]
    fn admin_link_signs_an_administrator_in() {
        let db = db();
        let said = type_in(&db, "admin-link").unwrap().unwrap();
        let token = said.split("#token=").nth(1).unwrap();
        let token = token.split('&').next().unwrap();
        let (account, _) = db.account_for_token(token).unwrap().unwrap();
        assert_eq!(account.username, "alpha");
        assert!(type_in(&db, "admin-link ALPHA").unwrap().is_ok());
        assert!(type_in(&db, "admin-link beta").unwrap().is_err());
    }

    #[test]
    fn unlinking_leaves_a_passphrase_that_works() {
        let db = db();
        assert!(type_in(&db, "unlink-kolbxyz").unwrap().is_err());
        assert!(type_in(&db, "unlink-kolbxyz beta").unwrap().is_err());

        db.link_kolbxyz("beta", &Person::for_tests("p1", "Kolb"))
            .unwrap();
        let said = type_in(&db, "unlink-kolbxyz beta").unwrap().unwrap();
        assert!(said.contains("the one it had before"), "{said}");
        assert!(db.verify_login("beta", "open sesame").unwrap().is_some());

        let gamma = Person::for_tests("p2", "Gamma");
        db.create_kolbxyz_account(AccountState::Active, &gamma)
            .unwrap();
        let said = type_in(&db, "unlink-kolbxyz gamma").unwrap().unwrap();
        let fresh = said.lines().nth(2).unwrap().trim();
        assert!(db.verify_login("gamma", fresh).unwrap().is_some());
        assert!(db.has_usable_passphrase("gamma").unwrap());
    }
}
