//! `[R:a-wakeup-finds-only-those-who-sleep]`: a state with its lock and its condition variable in one value. The only
//! change is made under the lock and wakes everybody before the lock is given back, and a wait tests again.
//!
//! ```
//! use {house_types::gate::Gate, std::{sync::Arc, thread}};
//! let gate = Arc::new(Gate::new(false));
//! let waker = thread::spawn({ let gate = Arc::clone(&gate); move || gate.change(|open| *open = true) });
//! gate.wait_for(|open| open.then_some(()));      // it comes back, whoever is first
//! waker.join().unwrap();
//! ```
//! A wakeup without a change does not exist:
//! ```compile_fail,E0599
//! # use house_types::gate::Gate;
//! Gate::new(false).notify_all();
//! ```
//! Nor does a look at the state that a change could follow unseen:
//! ```compile_fail,E0599
//! # use house_types::gate::Gate;
//! let open = *Gate::new(false).lock();
//! ```
#![expect(
    clippy::disallowed_types,
    reason = "the lock and the condition variable are private, and only used together"
)]
use crate::sync::{Condvar, Mutex, lock};

pub struct Gate<T> {
    state: Mutex<T>,
    changed: Condvar,
}

impl<T> Gate<T> {
    pub fn new(state: T) -> Self {
        Self {
            state: Mutex::new(state),
            changed: Condvar::new(),
        }
    }

    /// Changes the state and wakes every waiter. `f` runs under the lock: keep other code out of it.
    pub fn change<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut state = lock(&self.state);
        let out = f(&mut state);
        self.changed.notify_all();
        out
    }

    /// Waits until `test` gives something. A stop flag and a cancellation belong in the state too, so that `test`
    /// can see them.
    pub fn wait_for<R>(&self, mut test: impl FnMut(&mut T) -> Option<R>) -> R {
        let mut state = lock(&self.state);
        loop {
            if let Some(out) = test(&mut state) {
                return out;
            }
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}
