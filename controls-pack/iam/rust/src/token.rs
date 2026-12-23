//! R:a-token-is-verified-not-decoded, R:an-email-address-is-not-an-identity
#![allow(clippy::disallowed_methods, reason = "the one call of decode")]
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};

/// The text from the header. It has no claims to read.
pub struct RawToken(String);
impl RawToken {
    #[must_use]
    pub fn new(text: String) -> Self {
        Self(text)
    }
}

#[derive(Debug, thiserror::Error)]
#[error("the token was refused")]
pub struct Refused;

/// Who somebody is at a provider: the issuer and the subject together, for ever. Look an account up by this.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identity {
    issuer: String,
    subject: String,
}
impl Identity {
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }
}

/// An address to write to. No `Eq` and no `Hash`, so it is no key of a map and is never compared with another.
#[derive(Debug, Clone)]
pub struct ReportedEmail(String);
impl ReportedEmail {
    #[must_use]
    pub fn to_write_to(&self) -> &str {
        &self.0
    }
}

/// The claims of a token that passed. Only [`Verifier::verify`] makes one.
#[derive(Debug, Clone)]
pub struct Verified {
    identity: Identity,
    email: Option<ReportedEmail>,
}
impl Verified {
    #[must_use]
    pub fn identity(&self) -> &Identity {
        &self.identity
    }
    #[must_use]
    pub fn email(&self) -> Option<&ReportedEmail> {
        self.email.as_ref()
    }
}

#[derive(serde::Deserialize)]
struct Claims {
    iss: String,
    sub: String,
    email: Option<String>,
}

pub struct Verifier {
    key: DecodingKey,
    rules: Validation,
}
impl Verifier {
    /// The algorithm, the issuer and the audience are ours. None of them is read from the token.
    #[must_use]
    pub fn new(algorithm: Algorithm, key: DecodingKey, issuer: &str, audience: &str) -> Self {
        let mut rules = Validation::new(algorithm);
        rules.set_issuer(&[issuer]);
        rules.set_audience(&[audience]);
        rules.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        rules.validate_nbf = true;
        rules.leeway = 30;
        Self { key, rules }
    }
    pub fn verify(&self, token: &RawToken) -> Result<Verified, Refused> {
        let c = decode::<Claims>(&token.0, &self.key, &self.rules).map_err(|_| Refused)?.claims;
        Ok(Verified { identity: Identity { issuer: c.iss, subject: c.sub }, email: c.email.map(ReportedEmail) })
    }
}
