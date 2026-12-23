//! R:a-one-time-code-is-spent-in-one-step. What a code buys (a session, a new password) takes a [`Spent`], and only
//! the call that removed the code returns one. It is not `Clone`, so one code buys one thing.
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::{Mutex, PoisonError}};
use time::OffsetDateTime;

type Hash = [u8; 32];

/// Proof that this call, and no other, used the code up.
#[derive(Debug)]
#[must_use = "the code is gone: use what it bought"]
pub struct Spent<T>(T);
impl<T> Spent<T> {
    pub fn redeem(self) -> T {
        self.0
    }
}

/// The store. Behind it, in SQL: `DELETE FROM codes WHERE hash = ? AND expires_at > ? RETURNING owner`: one statement.
pub struct Codes<T>(Mutex<HashMap<Hash, (T, OffsetDateTime)>>);
impl<T> Default for Codes<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}
impl<T> Codes<T> {
    pub fn issue(&self, code: &str, buys: T, until: OffsetDateTime) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).insert(Sha256::digest(code).into(), (buys, until));
    }
    #[must_use]
    pub fn spend(&self, code: &str, now: OffsetDateTime) -> Option<Spent<T>> {
        let hash: Hash = Sha256::digest(code).into();
        let (buys, until) = self.0.lock().unwrap_or_else(PoisonError::into_inner).remove(&hash)?;
        (now < until).then_some(Spent(buys))
    }
}
