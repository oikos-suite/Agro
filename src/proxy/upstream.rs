//! The relay's way out: its own HTTP client, and the limits on what one account can ask of it.

use super::is_allowed_proxy_domain;
use crate::db::identity::Account;
use crate::rate_limit::FixedWindow;
use axum::body::Bytes;
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use std::time::Duration;
use tokio::sync::Semaphore;

/// Everything relayed is metadata: a page of lyrics or of search results. Audio never comes this
/// way, so an answer past this is not one a client asked for.
const MAX_ANSWER_BYTES: usize = 5 * 1024 * 1024;

/// Answers are held in memory while they arrive, so this and [`MAX_ANSWER_BYTES`] are together the
/// most the relay can occupy.
const MAX_IN_FLIGHT: usize = 16;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_REDIRECTS: usize = 5;

/// About one request a second, sustained. Showing lyrics takes at most three per track.
pub(super) const REQUESTS_PER_WINDOW: usize = 300;
const REQUEST_WINDOW: Duration = Duration::from_secs(300);

/// The largest answer worth keeping for the next person who asks, and how much of the disk one
/// account can fill that way before its answers are passed on without being kept.
const MAX_STORED_ANSWER: usize = 256 * 1024;
const STORED_PER_WINDOW: usize = 16 * 1024 * 1024;
const STORED_WINDOW: Duration = Duration::from_secs(3600);

/// What a request carries to the other side.
///
/// Named rather than excluded. The relay is there so the other side does not learn who is asking,
/// and a list of headers to remove is only as good as whoever last thought about it: the
/// dashboard's cookie and every `X-Forwarded-*` used to go through.
const REQUEST_HEADERS: [HeaderName; 3] = [header::ACCEPT, header::CONTENT_TYPE, header::USER_AGENT];

/// What an answer brings back. The other side speaks here on Agro's own origin, so it gets to
/// describe its body and nothing else.
const ANSWER_HEADERS: [HeaderName; 7] = [
    header::CONTENT_TYPE,
    header::CONTENT_ENCODING,
    header::CONTENT_LANGUAGE,
    header::CACHE_CONTROL,
    header::ETAG,
    header::LAST_MODIFIED,
    header::RETRY_AFTER,
];

pub(super) fn is_answer_header(name: &HeaderName) -> bool {
    ANSWER_HEADERS.contains(name)
}

pub(super) struct Answer {
    pub(super) status: StatusCode,
    pub(super) headers: HeaderMap,
    pub(super) body: Bytes,
}

pub struct Upstream {
    http: reqwest::Client,
    in_flight: Semaphore,
    requests: FixedWindow,
    stored: FixedWindow,
}

impl Upstream {
    pub fn new() -> reqwest::Result<Self> {
        Self::from_builder(reqwest::Client::builder())
    }

    pub(super) fn from_builder(builder: reqwest::ClientBuilder) -> reqwest::Result<Self> {
        // The allow-list is checked again at every hop. Without that, an open redirect on any
        // allowed site would lead anywhere this server can reach, its own network included.
        let stay_on_the_list = reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() > MAX_REDIRECTS {
                attempt.error("too many redirects")
            } else if attempt
                .url()
                .host_str()
                .is_some_and(is_allowed_proxy_domain)
            {
                attempt.follow()
            } else {
                attempt.error("redirected to a domain that is not allowed")
            }
        });
        Ok(Self {
            http: builder
                .connect_timeout(CONNECT_TIMEOUT)
                .timeout(TOTAL_TIMEOUT)
                .redirect(stay_on_the_list)
                .build()?,
            in_flight: Semaphore::new(MAX_IN_FLIGHT),
            requests: FixedWindow::new(),
            stored: FixedWindow::new(),
        })
    }

    /// Counts one request against an account and says whether it may go out.
    pub(super) fn admits(&self, account: &Account) -> bool {
        let budget = match account.is_new() {
            true => crate::trust::NEW_PROXY_REQUESTS,
            false => REQUESTS_PER_WINDOW,
        };
        self.requests
            .charge(&account.username, 1, budget, REQUEST_WINDOW)
    }

    /// Whether an answer may be kept for the next person who asks for the same address.
    ///
    /// Only a complete one: it is stored under the address alone, so anything else would become
    /// everybody's answer.
    pub(super) fn may_store(&self, username: &str, answer: &Answer) -> bool {
        answer.status == StatusCode::OK
            && answer.body.len() <= MAX_STORED_ANSWER
            && self.stored.charge(
                username,
                answer.body.len(),
                STORED_PER_WINDOW,
                STORED_WINDOW,
            )
    }

    pub(super) async fn fetch(
        &self,
        method: Method,
        url: reqwest::Url,
        headers: &HeaderMap,
        body: Bytes,
    ) -> Result<Answer, String> {
        let _slot = self
            .in_flight
            .acquire()
            .await
            .map_err(|e| format!("the relay is closed: {e}"))?;

        let mut request = self.http.request(method, url).body(body);
        for name in &REQUEST_HEADERS {
            if let Some(value) = headers.get(name) {
                request = request.header(name, value);
            }
        }
        let mut response = request.send().await.map_err(|e| e.to_string())?;

        let too_large = || format!("the answer is larger than {MAX_ANSWER_BYTES} bytes");
        if response
            .content_length()
            .is_some_and(|length| length > MAX_ANSWER_BYTES as u64)
        {
            return Err(too_large());
        }
        // Counted as it arrives as well, because a length is optional and only a claim.
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
            if body.len() + chunk.len() > MAX_ANSWER_BYTES {
                return Err(too_large());
            }
            body.extend_from_slice(&chunk);
        }

        let kept: Vec<(HeaderName, HeaderValue)> = response
            .headers()
            .iter()
            .filter(|(name, _)| is_answer_header(name))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        Ok(Answer {
            status: response.status(),
            headers: kept.into_iter().collect(),
            body: body.into(),
        })
    }
}
