//! R:a-credential-expires-and-has-an-owner. Needs secret.rs and access.rs.
use crate::{access::HumanId, secret::Secret};
use subtle::ConstantTimeEq;
use time::{Duration, OffsetDateTime};

#[derive(Debug, thiserror::Error)]
pub enum NotIssued {
    #[error("a key lives at most {} days", ApiKey::LONGEST.whole_days())]
    Lifetime,
    #[error("say what it is for")]
    NoPurpose,
    #[error(transparent)]
    Random(#[from] getrandom::Error),
}

/// What is stored of a key: its hash, never its text. Every key has an owner, a purpose and an end.
#[derive(Debug, Clone)]
pub struct ApiKey {
    hash: [u8; 32],
    owner: HumanId,
    purpose: String,
    until: OffsetDateTime,
}
impl ApiKey {
    pub const LONGEST: Duration = Duration::days(90);
    pub fn issue(owner: HumanId, purpose: &str, now: OffsetDateTime, lasts: Duration) -> Result<(Self, Secret), NotIssued> {
        if !lasts.is_positive() || lasts > Self::LONGEST {
            return Err(NotIssued::Lifetime);
        }
        if purpose.trim().is_empty() {
            return Err(NotIssued::NoPurpose);
        }
        let text = Secret::random()?;
        Ok((Self { hash: text.hash(), owner, purpose: purpose.trim().to_owned(), until: now + lasts }, text))
    }
    /// Its owner, if this is the key and it has not ended.
    #[must_use]
    pub fn accepts(&self, given: &Secret, now: OffsetDateTime) -> Option<&HumanId> {
        (bool::from(self.hash.ct_eq(&given.hash())) && now < self.until).then_some(&self.owner)
    }
    #[must_use]
    pub fn purpose(&self) -> &str {
        &self.purpose
    }
}
