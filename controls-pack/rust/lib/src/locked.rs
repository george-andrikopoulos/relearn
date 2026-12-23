//! R:a-lock-is-hidden-behind-sync-methods, R:async-all-the-way.
#![expect(clippy::disallowed_types, reason = "the one module that has a guard")]
use std::sync::{Mutex, PoisonError};

/// Shared data. No method returns a guard and the closure is not async, so no guard is held across an `.await`.
#[derive(Debug, Default)]
pub struct Locked<T>(Mutex<T>);

impl<T> Locked<T> {
    /// Around a value.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self(Mutex::new(value))
    }

    /// Runs `f` with the lock held. What `f` returns is dropped after the lock is released, so return the values and
    /// the wakers to drop or wake. `f` must not use this `Locked` again.
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut guard)
    }
}
