//! How much one account may move through the relay in a day.
//!
//! The relay writes nothing to disk, so no quota ever applied to it: one account could keep the
//! server's connection busy around the clock. A day rather than a transfer, because a long album is
//! ordinary and a thousand short ones are not.
//!
//! Spent by whoever asks for the bytes: the receiver of a direct transfer, the host of a jam for
//! what it uploads and each listener for what it takes. Never by the device that merely answers,
//! or a friend could use up somebody else's day.

use crate::db::identity::Account;
use crate::rate_limit::FixedWindow;
use std::time::Duration;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Around fifty lossless albums.
const DEFAULT_DAILY_GB: u64 = 20;

const KIB: u64 = 1024;

pub(super) struct Budget {
    /// In kibibytes, so that the count fits a `usize` on a 32-bit board. `None` is no limit.
    daily_kib: Option<usize>,
    /// The same for an account nobody has vouched for. See [`crate::trust`].
    new_daily_kib: Option<usize>,
    spent: FixedWindow,
}

impl Budget {
    pub(super) fn new(daily_bytes: Option<u64>, new_daily_bytes: Option<u64>) -> Self {
        let kib = |bytes: u64| usize::try_from(bytes / KIB).unwrap_or(usize::MAX - 1);
        Self {
            daily_kib: daily_bytes.map(kib),
            new_daily_kib: new_daily_bytes.map(kib),
            spent: FixedWindow::new(),
        }
    }

    /// Reads `AGRO_RELAY_DAILY_GB` and `AGRO_NEW_RELAY_DAILY_GB`; `0` removes that limit.
    pub(super) fn from_env() -> Self {
        let bytes = |name: &str, otherwise: u64| {
            let gigabytes = std::env::var(name)
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(otherwise);
            (gigabytes > 0).then(|| gigabytes.saturating_mul(KIB * KIB * KIB))
        };
        Self::new(
            bytes("AGRO_RELAY_DAILY_GB", DEFAULT_DAILY_GB),
            bytes("AGRO_NEW_RELAY_DAILY_GB", crate::trust::NEW_RELAY_DAILY_GB),
        )
    }

    /// Whether this account has anything left today.
    pub(super) fn has_room(&self, account: &Account) -> bool {
        self.spend(account, 0)
    }

    /// Counts `bytes` against the account and says whether they fit.
    ///
    /// An account whose storage is unlimited has no limit here either: that is how an operator
    /// already says they trust someone, and the administrator is always among them.
    pub(super) fn spend(&self, account: &Account, bytes: usize) -> bool {
        if account.effective_quota().is_none() {
            return true;
        }
        let limit = match account.is_new() {
            true => self.new_daily_kib,
            false => self.daily_kib,
        };
        let Some(daily_kib) = limit else {
            return true;
        };
        self.spent.charge(
            &account.username.to_lowercase(),
            bytes.div_ceil(KIB as usize),
            daily_kib,
            DAY,
        )
    }
}

/// What a stream ends with when the budget runs out halfway.
///
/// An error and not a clean end, because a clean end is what tells the other device that it has
/// the whole file.
pub(super) fn used_up() -> std::io::Error {
    std::io::Error::other(USED_UP)
}

pub(super) const USED_UP: &str = "this account has used up its relay allowance for today";
