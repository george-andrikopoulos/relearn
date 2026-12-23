//! R:a-sign-in-starts-a-new-session. Needs secret.rs.
use crate::secret::Secret;
use std::{collections::HashMap, sync::{Mutex, PoisonError}};

/// The id from the cookie, as sent. It opens nothing by itself.
pub struct SessionId(String);
impl SessionId {
    #[must_use]
    pub fn sent(text: &str) -> Self {
        Self(text.to_owned())
    }
}

/// A session that belongs to nobody yet: a basket, a language.
pub struct Anonymous {
    id: SessionId,
    kept: Vec<String>,
}
impl Anonymous {
    pub fn keep(&mut self, what: String) {
        self.kept.push(what);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    account: u64,
    kept: Vec<String>,
}
impl SignedIn {
    #[must_use]
    pub fn account(&self) -> u64 {
        self.account
    }
    #[must_use]
    pub fn kept(&self) -> &[String] {
        &self.kept
    }
}

enum State {
    Anonymous(Vec<String>),
    SignedIn(SignedIn),
}

/// The store has no method that puts an account on an id that exists already.
#[derive(Default)]
pub struct Sessions(Mutex<HashMap<[u8; 32], State>>);

fn key(id: &SessionId) -> [u8; 32] {
    Secret::new(id.0.clone().into_bytes()).hash()
}

impl Sessions {
    fn new_id(&self, state: State) -> Result<SessionId, getrandom::Error> {
        let id = SessionId(Secret::random()?.reveal_hex());
        self.0.lock().unwrap_or_else(PoisonError::into_inner).insert(key(&id), state);
        Ok(id)
    }
    /// An id that we did not give out, or that has signed in, is no anonymous session: a new one starts.
    pub fn anonymous(&self, sent: Option<SessionId>) -> Result<Anonymous, getrandom::Error> {
        if let Some(id) = sent {
            let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(State::Anonymous(kept)) = all.get(&key(&id)) {
                return Ok(Anonymous { kept: kept.clone(), id });
            }
        }
        Ok(Anonymous { id: self.new_id(State::Anonymous(vec![]))?, kept: vec![] })
    }
    /// Only while it is still anonymous: a save that comes late does not bring back an id that has ended.
    pub fn save(&self, session: &Anonymous) {
        if let Some(State::Anonymous(kept)) = self.0.lock().unwrap_or_else(PoisonError::into_inner).get_mut(&key(&session.id)) {
            kept.clone_from(&session.kept);
        }
    }
    /// Consumes the anonymous session, ends its id and returns a new one.
    pub fn sign_in(&self, before: Anonymous, account: u64) -> Result<SessionId, getrandom::Error> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).remove(&key(&before.id));
        self.new_id(State::SignedIn(SignedIn { account, kept: before.kept }))
    }
    #[must_use]
    pub fn signed_in(&self, id: &SessionId) -> Option<SignedIn> {
        match self.0.lock().unwrap_or_else(PoisonError::into_inner).get(&key(id))? {
            State::SignedIn(s) => Some(s.clone()),
            State::Anonymous(_) => None,
        }
    }
    pub fn sign_out(&self, id: &SessionId) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).remove(&key(id));
    }
    /// For the Set-Cookie line only.
    #[must_use]
    pub fn cookie(id: &SessionId) -> String {
        format!("__Host-session={}; Path=/; Secure; HttpOnly; SameSite=Lax", id.0)
    }
}
