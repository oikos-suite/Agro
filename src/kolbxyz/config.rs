//! What an operator sets to hand signing in over to a kolbxyz account.

use super::*;
use crate::db::identity::AccountState;
use crate::login::SignupMode;
use crate::sealing::Sealer;
use axum::extract::State;

/// How long people who were here before have to bring their things over, unless told otherwise.
const DEFAULT_LINK_DAYS: i64 = 60;

#[derive(Clone)]
pub struct Config {
    /// The kolbxyz account's address.
    pub account: String,
    /// What Agro is called over there. Wanda signs in through this server, so it has no name.
    pub app: String,
    /// Proves to the kolbxyz account that it is this server asking.
    pub key: String,
    /// This server's own address, as browsers see it.
    pub home: String,
    /// `None` for no closing date.
    pub link_days: Option<i64>,
    /// What the account of someone new starts as, or `None` where nobody new is taken.
    pub newcomers: Option<AccountState>,
    /// Seals the tokens that ask about each sign-in.
    pub sealer: Sealer,
}

impl Config {
    /// Reads the configuration, or `None` on a server that keeps its own accounts.
    ///
    /// `AGRO_KOLBXYZ_URL` is what asks for it. Asked for and incomplete, it stays off and says so
    /// in the log: the server goes on working as it did, which is better than a button that fails.
    pub fn from_env() -> Option<Self> {
        let get = |key: &str| {
            std::env::var(key)
                .ok()
                .map(|v| v.trim().trim_end_matches('/').to_string())
                .filter(|v| !v.is_empty())
        };
        let account = get("AGRO_KOLBXYZ_URL")?;
        Self::read(account, get)
            .inspect_err(|why| tracing::error!("Signing in with kolbxyz stays off: {why}"))
            .ok()
    }

    fn read(account: String, get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let key = get("AGRO_KOLBXYZ_KEY")
            .ok_or("AGRO_KOLBXYZ_KEY is not set (kolbxyz-account app-key agro)")?;
        let home = get("AGRO_PUBLIC_URL")
            .ok_or("AGRO_PUBLIC_URL is not set, so nobody could be sent back here")?;
        for (name, address) in [("AGRO_KOLBXYZ_URL", &account), ("AGRO_PUBLIC_URL", &home)] {
            if !is_safe(address) {
                return Err(format!("{name} must be an https address"));
            }
        }
        let link_days = match get("AGRO_KOLBXYZ_LINK_DAYS") {
            None => DEFAULT_LINK_DAYS,
            Some(days) => days
                .parse()
                .ok()
                .filter(|days| *days >= 0)
                .ok_or("AGRO_KOLBXYZ_LINK_DAYS is a number of days, 0 for no closing date")?,
        };
        Ok(Self {
            account,
            app: get("AGRO_KOLBXYZ_APP").unwrap_or_else(|| "agro".into()),
            key,
            home,
            link_days: (link_days > 0).then_some(link_days),
            newcomers: newcomers(get("AGRO_SIGNUP").as_deref()),
            sealer: Sealer::from_env()?,
        })
    }

    /// Where the kolbxyz account sends people back. Registered there word for word.
    pub(super) fn return_address(&self) -> String {
        format!("{}/api/v1/kolbxyz/callback", self.home)
    }
}

/// What `AGRO_SIGNUP` comes to for people who arrive with a kolbxyz account.
///
/// Unset, they are let in: kolbxyz already limits who can have an account and how many, and a new
/// one here starts at the lowest level. Anything an operator did write is kept to, and a word this
/// does not know means approval, as it does everywhere else.
fn newcomers(signup: Option<&str>) -> Option<AccountState> {
    let Some(signup) = signup else {
        return Some(AccountState::Active);
    };
    match SignupMode::parse(signup) {
        SignupMode::Approval => Some(AccountState::Pending),
        // There is no asking for a code between the kolbxyz account and here.
        SignupMode::Invite | SignupMode::Closed => None,
    }
}

/// Codes and tokens travel to both addresses, so plain http is for trying it on one machine.
fn is_safe(address: &str) -> bool {
    reqwest::Url::parse(address).is_ok_and(|url| {
        url.scheme() == "https"
            || (url.scheme() == "http" && matches!(url.host_str(), Some("localhost" | "127.0.0.1")))
    })
}

/// `GET /api/v1/kolbxyz/config` — whether this server signs in with kolbxyz, and where that is.
#[utoipa::path(
    get,
    path = "/api/v1/kolbxyz/config",
    tag = "kolbxyz",
    responses((status = 200, description = "`{ enabled: false }`, or `{ enabled: true, account }` with the address \
                                             where people look after their kolbxyz account")),
)]
pub async fn config(State(state): State<AppState>) -> Response {
    Json(match &state.kolbxyz {
        Some(kolbxyz) => json!({ "enabled": true, "account": kolbxyz.config.account }),
        None => json!({ "enabled": false }),
    })
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPLETE: [(&str, &str); 3] = [
        ("AGRO_KOLBXYZ_KEY", "key"),
        ("AGRO_PUBLIC_URL", "https://agro.example.com"),
        ("AGRO_SIGNUP", "approval"),
    ];

    /// Reads a complete configuration with one thing changed.
    fn with(name: &str, value: Option<&str>) -> Result<Config, String> {
        let _env = crate::totp::tests::with_key();
        Config::read("https://account.example.com".into(), |key| {
            let found = COMPLETE.iter().find(|(set, _)| *set == key);
            match key == name {
                true => value.map(str::to_string),
                false => found.map(|(_, value)| value.to_string()),
            }
        })
    }

    #[test]
    fn what_is_missing_or_unsafe_leaves_it_off() {
        for (name, value) in [
            ("AGRO_KOLBXYZ_KEY", None),
            ("AGRO_PUBLIC_URL", None),
            ("AGRO_PUBLIC_URL", Some("http://agro.example.com")),
            ("AGRO_PUBLIC_URL", Some("agro.example.com")),
            ("AGRO_KOLBXYZ_LINK_DAYS", Some("two months")),
            ("AGRO_KOLBXYZ_LINK_DAYS", Some("-1")),
        ] {
            assert!(with(name, value).is_err(), "{name} = {value:?}");
        }
        let trying_it = with("AGRO_PUBLIC_URL", Some("http://localhost:8700")).unwrap();
        assert_eq!(
            trying_it.return_address(),
            "http://localhost:8700/api/v1/kolbxyz/callback"
        );
    }

    #[test]
    fn people_have_sixty_days_to_link_unless_told_otherwise() {
        let days = |value| with("AGRO_KOLBXYZ_LINK_DAYS", value).unwrap().link_days;
        assert_eq!(days(None), Some(60));
        assert_eq!(days(Some("14")), Some(14));
        assert_eq!(days(Some("0")), None);
    }

    #[test]
    fn who_is_taken_follows_what_the_operator_wrote() {
        let state = |value| with("AGRO_SIGNUP", value).unwrap().newcomers;
        assert_eq!(state(None), Some(AccountState::Active));
        assert_eq!(state(Some("approval")), Some(AccountState::Pending));
        assert_eq!(state(Some("aproval")), Some(AccountState::Pending));
        assert_eq!(state(Some("invite")), None);
        assert_eq!(state(Some("closed")), None);
    }

    /// `__Host-` keeps the games, which live under the same domain, from planting the cookie.
    #[test]
    fn the_cookie_is_this_host_s_alone() {
        let config = with("", None).unwrap();
        let cookie = super::browser::marking_cookie(&config, "mark");
        assert!(cookie.starts_with("__Host-agro_kolbxyz=mark; Path=/;"));
        assert!(cookie.ends_with("; HttpOnly; SameSite=Lax; Secure"));
        let mut headers = HeaderMap::new();
        headers.insert("cookie", "agro_kolbxyz=mark".parse().unwrap());
        assert!(!super::browser::carries(&config, &headers, "mark"));
    }
}
