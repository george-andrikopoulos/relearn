//! `[R:a-worker-that-stops-tells-its-waiters]`: an unanswered [`Reply`] answers for itself when it goes.
//!
//! ```
//! use house_types::reply::{NoAnswer, reply};
//! use std::time::Duration;
//! let (to, waiter) = reply::<u32>();
//! drop(to);                                                      // any early return, `?` or panic
//! assert_eq!(waiter.wait(Duration::from_secs(1)), Err(NoAnswer::WorkerStopped));
//! ```
//! Two answers do not compile:
//! ```compile_fail,E0382
//! let (to, _waiter) = house_types::reply::reply();
//! to.answer(1);
//! to.answer(2);
//! ```
use std::{
    sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel},
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoAnswer {
    /// The worker let go of the job. This is final.
    WorkerStopped,
    /// Something still holds the job: a worker that is stuck, or a leaked handle.
    StillHeld,
}

#[must_use = "dropping it tells the waiter that the worker stopped"]
pub struct Reply<T>(SyncSender<T>);

#[must_use]
pub struct Waiter<T>(Receiver<T>);

pub fn reply<T>() -> (Reply<T>, Waiter<T>) {
    let (tx, rx) = sync_channel(1);
    (Reply(tx), Waiter(rx))
}

impl<T> Reply<T> {
    pub fn answer(self, value: T) {
        // The room for one is free, so this does not block. An error means that nobody waits.
        drop(self.0.send(value));
    }
}

impl<T> Waiter<T> {
    /// # Errors
    /// [`NoAnswer`], which says whether waiting longer can help.
    pub fn wait(self, limit: Duration) -> Result<T, NoAnswer> {
        self.0.recv_timeout(limit).map_err(|e| match e {
            RecvTimeoutError::Disconnected => NoAnswer::WorkerStopped,
            RecvTimeoutError::Timeout => NoAnswer::StillHeld,
        })
    }
}
