//! R:a-poll-keeps-the-latest-waker.
use std::task::{Context, Poll, Waker};

/// The waker of the task that polled last. Keep it under the same lock as the condition.
#[derive(Debug, Default)]
pub struct WakerSlot(Option<Waker>);

impl WakerSlot {
    /// Empty.
    #[must_use]
    pub const fn new() -> Self {
        Self(None)
    }

    /// Stores this task's waker and returns `Pending`: the two belong together.
    pub fn park<T>(&mut self, cx: &Context<'_>) -> Poll<T> {
        #[expect(clippy::disallowed_methods, reason = "the one place that stores a waker")]
        let latest = cx.waker();
        match &mut self.0 {
            Some(waker) => waker.clone_from(latest),
            None => {
                // kept until the event
                self.0 = Some(latest.clone());
            }
        }
        Poll::Pending
    }

    /// Takes the waker. Release the lock, then call `wake` on it.
    #[must_use = "wake it after the lock is released"]
    pub const fn take(&mut self) -> Option<Waker> {
        self.0.take()
    }
}
