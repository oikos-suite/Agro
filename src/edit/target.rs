//! Which music server the editor answers to.

/// The Subsonic-compatible server that scans `AGRO_LIBRARY_ROOT`.
///
/// Named by the operator, never by a client: the unlock request makes Agro call this address with a
/// password, and letting a request choose the address would turn that call into a way to probe the
/// server's network and to hand someone else's server the password.
#[derive(Clone, Debug)]
pub struct EditTarget {
    pub name: String,
    pub base_url: reqwest::Url,
}

impl EditTarget {
    pub fn from_env() -> Option<Self> {
        let raw = std::env::var("AGRO_SUBSONIC_URL").ok()?;
        let name = std::env::var("AGRO_SUBSONIC_NAME").ok();
        match Self::parse(&raw, name.as_deref()) {
            Ok(target) => Some(target),
            Err(reason) => {
                tracing::error!("AGRO_SUBSONIC_URL is unusable, editing stays off: {reason}");
                None
            }
        }
    }

    pub fn parse(raw: &str, name: Option<&str>) -> Result<Self, String> {
        let mut base_url =
            reqwest::Url::parse(raw.trim()).map_err(|e| format!("not a URL: {e}"))?;
        if !matches!(base_url.scheme(), "http" | "https") {
            return Err("only http and https are supported".to_string());
        }
        if base_url.host_str().is_none() {
            return Err("the URL has no host".to_string());
        }
        // `join` replaces the last segment unless the path ends in a slash.
        if !base_url.path().ends_with('/') {
            let path = format!("{}/", base_url.path());
            base_url.set_path(&path);
        }
        let name = name
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .or_else(|| base_url.host_str().map(str::to_string))
            .unwrap_or_default();
        Ok(EditTarget { name, base_url })
    }

    /// `rest/<method>.view` under the server's base address.
    pub fn endpoint(&self, method: &str) -> Result<reqwest::Url, String> {
        self.base_url
            .join(&format!("rest/{method}.view"))
            .map_err(|e| format!("bad endpoint: {e}"))
    }
}
