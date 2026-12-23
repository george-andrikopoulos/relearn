//! R:a-return-address-is-parsed-before-it-is-followed
use axum::response::{IntoResponse, Response};
use http::{HeaderValue, StatusCode, header};
use url::Url;

/// An absolute address on our own site, as a browser would read it. Only [`SafeReturn::parse`] makes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeReturn(Url);

impl SafeReturn {
    /// `base` comes from the configuration, never from the `Host` header. A foreign address becomes the home page.
    #[must_use]
    pub fn parse(base: &Url, given: Option<&str>) -> Self {
        let home = || base.join("/").unwrap_or_else(|_| base.clone());
        let Some(to) = given.and_then(|g| base.join(g).ok()) else { return Self(home()) };
        // The origin of blob:https://own.example/1 is https://own.example, so the scheme is compared as well.
        let own = to.scheme() == base.scheme() && to.origin() == base.origin();
        // A name and password in front of the host are for no page of ours.
        let plain = to.username().is_empty() && to.password().is_none();
        Self(if own && plain { to } else { home() })
    }
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// The only redirect: `axum::response::Redirect` is banned in clippy.toml.
impl IntoResponse for SafeReturn {
    fn into_response(self) -> Response {
        let to = HeaderValue::from_str(self.as_str()).expect("a parsed address is ASCII with no control character");
        (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response()
    }
}
