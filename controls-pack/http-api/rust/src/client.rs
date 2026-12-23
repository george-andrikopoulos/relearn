//! R:a-credential-stays-with-its-origin, R:a-server-checks-the-address-it-connects-to
#![allow(clippy::disallowed_methods, reason = "the one place that makes a client")]
use reqwest::{Client, RequestBuilder, Response, dns::{Addrs, Name, Resolve, Resolving}, header::HeaderValue, redirect::Policy};
use std::{net::{IpAddr, Ipv4Addr, SocketAddr}, sync::Arc, time::Duration};
use url::{Host, Url};

#[derive(Debug, thiserror::Error)]
pub enum CallError {
    #[error("the address is inside our own network, or is no http address")]
    Refused,
    #[error("{0} is not a path on the partner's origin")]
    OtherOrigin(String),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
}

fn client(resolver: Option<Arc<dyn Resolve>>) -> Result<Client, reqwest::Error> {
    // A 3xx comes back as an answer. No proxy from the environment: the address check would see the proxy's name.
    let b = Client::builder().redirect(Policy::none()).timeout(Duration::from_secs(10)).no_proxy();
    match resolver { Some(r) => b.dns_resolver(r), None => b }.build()
}

/// Calls one partner with one secret. The secret goes to that origin and to no other.
pub struct Partner {
    http: Client,
    base: Url,
    secret: HeaderValue,
}
impl Partner {
    pub fn new(base: Url, mut secret: HeaderValue) -> Result<Self, CallError> {
        secret.set_sensitive(true);
        Ok(Self { http: client(None)?, base, secret })
    }
    pub fn request(&self, method: http::Method, path: &str) -> Result<RequestBuilder, CallError> {
        let to = self.base.join(path).map_err(|_| CallError::OtherOrigin(path.to_owned()))?;
        if to.origin() != self.base.origin() || to.scheme() != self.base.scheme() {
            return Err(CallError::OtherOrigin(path.to_owned()));
        }
        Ok(self.http.request(method, to).header(http::header::AUTHORIZATION, self.secret.clone()))
    }
}

/// Whether an address belongs to this machine, this network or no one host at all.
#[must_use]
pub fn is_inside(ip: IpAddr) -> bool {
    let v4 = |a: Ipv4Addr| {
        let [x, y, z, _] = a.octets();
        a.is_loopback() || a.is_private() || a.is_link_local() || a.is_multicast() || a.is_broadcast() || x == 0 || x >= 240
            || (x == 100 && (64..128).contains(&y)) || (x == 198 && (18..20).contains(&y)) || (x, y, z) == (192, 0, 0)
    };
    match ip.to_canonical() {
        IpAddr::V4(a) => v4(a),
        IpAddr::V6(a) => {
            let s = a.segments();
            // ::/96 and ::1, ULA, link-local, multicast; then the forms that carry an IPv4 address, refused whole.
            s[..6] == [0; 6] || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80 || (s[0] & 0xffc0) == 0xfec0 || a.is_multicast()
                || (s[0] == 0x64 && s[1] == 0xff9b) || s[0] == 0x2002 || (s[0] == 0x2001 && s[1] == 0)
        }
    }
}

struct OutsideOnly;
impl Resolve for OutsideOnly {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            // The addresses checked here are the ones that the connection uses: nothing asks DNS again.
            let found: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            if found.is_empty() || found.iter().any(|a| is_inside(a.ip())) {
                return Err(Box::new(CallError::Refused).into());
            }
            Ok(Box::new(found.into_iter()) as Addrs)
        })
    }
}

/// Fetches an address that a user gave. It carries nothing of ours and follows no redirect.
pub struct Outside(Client);
impl Outside {
    pub fn new() -> Result<Self, CallError> {
        Ok(Self(client(Some(Arc::new(OutsideOnly)))?))
    }
    pub async fn get(&self, url: Url) -> Result<Response, CallError> {
        let ok = matches!(url.scheme(), "http" | "https") && url.username().is_empty() && url.password().is_none()
            && match url.host() {
                Some(Host::Domain(_)) => true, // the resolver checks it
                Some(Host::Ipv4(a)) => !is_inside(a.into()),
                Some(Host::Ipv6(a)) => !is_inside(a.into()),
                None => false,
            };
        if ok { Ok(self.0.get(url).send().await?) } else { Err(CallError::Refused) }
    }
}
