//! `[R:only-your-own-code-runs-under-a-lock]`: a [`Listener`] can only be queued under the lock; it runs
//! after the unlock. A second lock under the first does not compile, because the thread's one
//! [`LockKey`] is lent out.
//!
//! ```
//! use {house_types::event_lock::{EventLock, Listener, LockKey}, std::sync::Arc};
//! let state = Arc::new(EventLock::new((0u32, Vec::new())));
//! let again = Arc::clone(&state);
//! let mut key = LockKey::take().expect("the first one in this thread");
//! state.with(&mut key, |s, _| s.1.push(Listener::new(move |key, n: &u32| {
//!     again.with(key, |s, _| s.0 += n);           // calls back into the same lock
//! })));
//! state.with(&mut key, |s, after| for l in &s.1 { after.notify(l, 5) });
//! assert_eq!(state.with(&mut key, |s, _| s.0), 5);
//! ```
//! Calling a listener under the lock:
//! ```compile_fail,E0599
//! # use house_types::event_lock::*;
//! # let (m, mut key) = (EventLock::new(vec![Listener::new(|_, _: &u32| {})]), LockKey::take().unwrap());
//! m.with(&mut key, |s, _| s[0].call(&5));
//! ```
//! Taking a second lock under the first:
//! ```compile_fail,E0499
//! # use house_types::event_lock::*;
//! # let (a, b, mut key) = (EventLock::new(1), EventLock::new(2), LockKey::take().unwrap());
//! a.with(&mut key, |_, _| b.with(&mut key, |_, _| ()));
//! ```
//! Keeping the guarded value for later:
//! ```compile_fail
//! # use house_types::event_lock::*;
//! # let (a, mut key) = (EventLock::new(String::new()), LockKey::take().unwrap());
//! let leaked: &mut String = a.with(&mut key, |s, _| s);
//! ```
#![expect(
    clippy::disallowed_types,
    reason = "the lock is private, and no foreign code runs under it"
)]
use crate::sync::{Mutex, lock};
use std::{cell::Cell, marker::PhantomData, sync::Arc};

thread_local!(static LENT: Cell<bool> = const { Cell::new(false) });

/// The right of this thread to hold one lock. There is one per thread, and it stays there.
pub struct LockKey(PhantomData<*const ()>);

impl LockKey {
    /// `None` when this thread has it already.
    #[must_use]
    pub fn take() -> Option<Self> {
        (!LENT.replace(true)).then_some(Self(PhantomData))
    }
}

impl Drop for LockKey {
    fn drop(&mut self) {
        LENT.set(false);
    }
}

/// Somebody else's code. It has no public call.
pub struct Listener<E>(Arc<Call<E>>);

type Call<E> = dyn Fn(&mut LockKey, &E) + Send + Sync;

impl<E> Listener<E> {
    pub fn new(f: impl Fn(&mut LockKey, &E) + Send + Sync + 'static) -> Self {
        Self(Arc::new(f))
    }
}

/// What to do after the unlock, in order.
#[derive(Default)]
pub struct AfterUnlock(Vec<Box<Step>>);

type Step = dyn FnOnce(&mut LockKey);

impl AfterUnlock {
    pub fn notify<E: 'static>(&mut self, to: &Listener<E>, event: E) {
        let f = Arc::clone(&to.0);
        self.0.push(Box::new(move |key| f(key, &event)));
    }

    /// Dropping a value of somebody else's type runs their code too.
    pub fn drop_later(&mut self, value: impl Sized + 'static) {
        self.0.push(Box::new(move |_| drop(value)));
    }
}

pub struct EventLock<T>(Mutex<T>);

impl<T> EventLock<T> {
    pub fn new(state: T) -> Self {
        Self(Mutex::new(state))
    }

    pub fn with<R>(&self, key: &mut LockKey, f: impl FnOnce(&mut T, &mut AfterUnlock) -> R) -> R {
        let mut after = AfterUnlock::default(); // declared first: on a panic it goes after the guard
        let out = {
            let mut state = lock(&self.0);
            f(&mut state, &mut after)
        };
        for step in after.0 {
            step(key);
        }
        out
    }
}
