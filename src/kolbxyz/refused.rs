//! The answers that are not the one hoped for, as pages and as JSON.

use super::*;
use crate::db::kolbxyz::LinkRefused;

/// Why a page was not given what it asked for. The dashboard has the words for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Delegation is off on this server.
    Off,
    TooMany,
    /// There is no sign-in in progress in this browser, or it took too long.
    StartAgain,
    /// They said no.
    Cancelled,
    /// The kolbxyz account is suspended.
    Suspended,
    /// The kolbxyz account did not answer, or not usefully.
    Away,
    /// The account here is not one that can be used now.
    NotActive,
    /// The passkey was not used just now, or not a passkey: the recovery code was.
    NotProved,
    /// Someone proved who they are, and it is not whose account this is.
    OtherPerson,
    /// This server takes nobody new.
    Closed,
    /// That person has an account here already, or that account belongs to somebody.
    AlreadyLinked,
    Broken,
}

impl Refused {
    pub(super) fn code(self) -> &'static str {
        match self {
            Refused::Off => "off",
            Refused::TooMany => "too_many",
            Refused::StartAgain => "start_again",
            Refused::Cancelled => "cancelled",
            Refused::Suspended => "suspended",
            Refused::Away => "away",
            Refused::NotActive => "not_active",
            Refused::NotProved => "not_proved",
            Refused::OtherPerson => "other_person",
            Refused::Closed => "closed",
            Refused::AlreadyLinked => "already_linked",
            Refused::Broken => "broken",
        }
    }

    fn status(self) -> StatusCode {
        match self {
            Refused::Off => StatusCode::NOT_FOUND,
            Refused::TooMany => StatusCode::TOO_MANY_REQUESTS,
            Refused::StartAgain | Refused::Cancelled => StatusCode::BAD_REQUEST,
            Refused::AlreadyLinked => StatusCode::CONFLICT,
            Refused::Away => StatusCode::BAD_GATEWAY,
            Refused::Broken => StatusCode::INTERNAL_SERVER_ERROR,
            _ => StatusCode::FORBIDDEN,
        }
    }

    /// Sends the browser to the dashboard, which says it.
    ///
    /// Only ever one of the codes above, so nothing that came from outside is put in an address.
    pub(super) fn to_page(self) -> Response {
        axum::response::Redirect::to(&format!("/#kolbxyzError={}", self.code())).into_response()
    }
}

/// What an API request gets.
impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        (self.status(), Json(json!({ "error": self.code() }))).into_response()
    }
}

impl From<rusqlite::Error> for Refused {
    fn from(error: rusqlite::Error) -> Self {
        tracing::error!("signing in with kolbxyz: {error}");
        Refused::Broken
    }
}

impl From<LinkRefused> for Refused {
    fn from(refused: LinkRefused) -> Self {
        match refused {
            LinkRefused::PersonTaken | LinkRefused::AccountTaken => Refused::AlreadyLinked,
            LinkRefused::NoSuchAccount => Refused::StartAgain,
            LinkRefused::Database(error) => {
                tracing::error!("signing in with kolbxyz: {error}");
                Refused::Broken
            }
        }
    }
}
