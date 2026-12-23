//! R:an-oauth-client-uses-pkce-and-exact-redirects. Needs secret.rs.
//! The only sign-in there is: the authorization code flow, with PKCE S256, `state` and `nonce`.
use crate::secret::Secret;
use sha2::{Digest, Sha256};
use url::Url;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum OAuthError {
    #[error("a redirect address is https, or http on 127.0.0.1 or [::1], with no * and no fragment")]
    Redirect,
    #[error("the answer belongs to another sign-in")]
    State,
    #[error("no randomness")]
    Random,
}

/// One registered address, sent letter for letter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedirectUri(String);
impl RedirectUri {
    pub fn parse(text: &str) -> Result<Self, OAuthError> {
        let url = Url::parse(text).map_err(|_| OAuthError::Redirect)?;
        let local = matches!(url.host_str(), Some("127.0.0.1" | "[::1]"));
        let scheme = url.scheme() == "https" || (url.scheme() == "http" && local);
        let exact = !text.contains('*') && url.fragment().is_none() && url.username().is_empty();
        if scheme && exact { Ok(Self(text.to_owned())) } else { Err(OAuthError::Redirect) }
    }
}

pub struct Client {
    authorize: Url,
    id: String,
    redirect: RedirectUri,
}
impl Client {
    #[must_use]
    pub fn new(authorize: Url, id: impl Into<String>, redirect: RedirectUri) -> Self {
        Self { authorize, id: id.into(), redirect }
    }
}

/// A sign-in that has begun. Keep it in the server's session of this browser. Not `Clone`: the answer consumes it.
#[derive(Debug)]
pub struct Pending {
    state: Secret,
    nonce: Secret,
    verifier: Secret,
    redirect: RedirectUri,
}
/// The form of the token request. Only [`Pending::answered`] makes one, after the state was right.
#[derive(Debug)]
pub struct Exchange {
    form: Vec<(&'static str, String)>,
    nonce: Secret,
}

fn base64url(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = c.iter().fold(0u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - c.len()));
        out.extend((0..=c.len()).map(|i| char::from(LETTERS[(n >> (18 - 6 * i) & 63) as usize])));
    }
    out
}

impl Pending {
    pub fn begin(client: &Client) -> Result<(Self, Url), OAuthError> {
        let new = || Secret::random().map_err(|_| OAuthError::Random);
        let p = Self { state: new()?, nonce: new()?, verifier: new()?, redirect: client.redirect.clone() };
        let mut to = client.authorize.clone();
        to.query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", &client.id)
            .append_pair("redirect_uri", &client.redirect.0)
            .append_pair("scope", "openid")
            .append_pair("state", &p.state.reveal_hex())
            .append_pair("nonce", &p.nonce.reveal_hex())
            .append_pair("code_challenge_method", "S256")
            .append_pair("code_challenge", &base64url(&Sha256::digest(p.verifier.reveal_hex())));
        Ok((p, to))
    }
    pub fn answered(self, state: &str, code: &str) -> Result<Exchange, OAuthError> {
        if !Secret::new(self.state.reveal_hex().into_bytes()).matches(state.as_bytes()) {
            return Err(OAuthError::State);
        }
        let form = vec![
            ("grant_type", "authorization_code".into()),
            ("code", code.to_owned()),
            ("redirect_uri", self.redirect.0),
            ("code_verifier", self.verifier.reveal_hex()),
        ];
        Ok(Exchange { form, nonce: self.nonce })
    }
}
impl Exchange {
    #[must_use]
    pub fn form(&self) -> &[(&'static str, String)] {
        &self.form
    }
    /// Compare with the `nonce` claim of the verified ID token.
    #[must_use]
    pub fn nonce_is(&self, claim: &str) -> bool {
        Secret::new(self.nonce.reveal_hex().into_bytes()).matches(claim.as_bytes())
    }
}
