//! R:a-signed-in-user-is-a-type, R:a-forwarded-address-is-a-claim, R:a-cross-origin-grant-names-its-origins,
//! R:a-local-server-checks-host-and-origin
#![allow(clippy::disallowed_types, clippy::disallowed_methods, reason = "the one place that reads the raw address and makes the grant")]
use crate::{Edge, answer::ApiError};
use axum::extract::{ConnectInfo, FromRef, FromRequestParts};
use http::{HeaderMap, HeaderValue, Method, header, request::Parts};
use ipnet::IpNet;
use std::net::{IpAddr, SocketAddr};
use tower_http::cors::{AllowOrigin, CorsLayer};
use url::{Origin, Url};

/// How a request proves who sent it: a session store, or a verified token. The application has one.
pub trait Session: Send + Sync {
    fn subject(&self, headers: &HeaderMap) -> Option<String>;
}

/// A handler that needs the user asks for this. There is no other way to make one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    subject: String,
}
impl SignedIn {
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }
}
impl<S: Send + Sync> FromRequestParts<S> for SignedIn
where
    Edge: FromRef<S>,
{
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let subject = Edge::from_ref(state).session.subject(&parts.headers).ok_or(ApiError::NotSignedIn)?;
        Ok(Self { subject })
    }
}

/// The networks of our own proxies. Empty: every forwarded header is ignored.
#[derive(Debug, Default)]
pub struct TrustedProxies(Vec<IpNet>);
impl TrustedProxies {
    pub fn parse(list: &[&str]) -> Result<Self, ipnet::AddrParseError> {
        list.iter().map(|n| n.parse()).collect::<Result<_, _>>().map(Self)
    }
    fn holds(&self, ip: IpAddr) -> bool {
        self.0.iter().any(|n| n.contains(&ip.to_canonical()))
    }
}

/// The client as our own proxies saw it. For limits and logs, never for access.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClientAddr(IpAddr);
impl ClientAddr {
    #[must_use]
    pub fn ip(self) -> IpAddr {
        self.0
    }
    /// From the right, past the proxies that we know, to the first address that is not one of them. A text that is
    /// no address ends the walk at the last one that was true.
    #[must_use]
    pub fn of(peer: IpAddr, headers: &HeaderMap, proxies: &TrustedProxies) -> Self {
        let peer = peer.to_canonical();
        let lines: Vec<_> = headers.get_all("x-forwarded-for").iter().map(|v| v.to_str().unwrap_or("?")).collect();
        let joined = lines.join(",");
        let mut now = peer;
        for claim in joined.rsplit(',').map(str::trim) {
            if !proxies.holds(now) {
                break;
            }
            let Ok(ip) = claim.parse::<IpAddr>() else { break };
            now = ip.to_canonical();
        }
        Self(now)
    }
}
impl<S: Send + Sync> FromRequestParts<S> for ClientAddr
where
    Edge: FromRef<S>,
{
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let ConnectInfo(peer) = ConnectInfo::<SocketAddr>::from_request_parts(parts, state)
            .await
            .map_err(|e| ApiError::Internal(crate::answer::Reference::log(&e)))?;
        Ok(Self::of(peer.ip(), &parts.headers, &Edge::from_ref(state).proxies))
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{0} is no origin: write scheme, host and port, with no path and no *")]
pub struct NotAnOrigin(String);

/// The sites that may read answers with a user's cookie, by name.
#[derive(Debug, Default)]
pub struct Origins(Vec<String>);
impl Origins {
    /// Refuses `*`, `null`, a path and a wildcard, so the mistake stops the start and not a user.
    pub fn parse(list: &[&str]) -> Result<Self, NotAnOrigin> {
        list.iter()
            .map(|text| {
                let no = || NotAnOrigin((*text).to_owned());
                let url = Url::parse(text).map_err(|_| no())?;
                match url.origin() {
                    Origin::Tuple(..) if !text.contains('*') && url.origin().ascii_serialization() == *text => Ok((*text).to_owned()),
                    Origin::Tuple(..) | Origin::Opaque(_) => Err(no()),
                }
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
    #[must_use]
    pub fn holds(&self, origin: &HeaderValue) -> bool {
        self.0.iter().any(|o| o.as_bytes() == origin.as_bytes())
    }
    /// The only CORS layer: the names, credentials, and `Vary: Origin`.
    pub fn layer(&self) -> CorsLayer {
        let names = self.0.iter().map(|o| HeaderValue::from_str(o).expect("a serialised origin is ASCII"));
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(names))
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
            .allow_headers([header::CONTENT_TYPE, http::HeaderName::from_static("idempotency-key")])
            .allow_credentials(true)
    }
    /// Whether this request may act: not from a page of another site. A program that is no browser sends neither.
    #[must_use]
    pub fn admits(&self, headers: &HeaderMap) -> bool {
        if let Some(origin) = headers.get(header::ORIGIN) {
            return self.holds(origin);
        }
        headers.get("sec-fetch-site").is_none_or(|v| v == "same-origin" || v == "none")
    }
}

/// The names under which a server on this machine may be addressed, with the port.
#[derive(Debug, Clone)]
pub struct LocalHosts(Vec<String>);
impl LocalHosts {
    #[must_use]
    pub fn on_port(port: u16) -> Self {
        Self(["localhost", "127.0.0.1", "[::1]"].map(|h| format!("{h}:{port}")).to_vec())
    }
    #[must_use]
    pub fn admits(&self, headers: &HeaderMap) -> bool {
        let is = |v: &HeaderValue, prefix: &str| self.0.iter().any(|h| v.as_bytes() == format!("{prefix}{h}").as_bytes());
        let mut hosts = headers.get_all(header::HOST).iter();
        let host = hosts.next().is_some_and(|h| is(h, "")) && hosts.next().is_none();
        host && headers.get(header::ORIGIN).is_none_or(|o| is(o, "http://"))
            && headers.get("sec-fetch-site").is_none_or(|v| v != "cross-site")
    }
}
