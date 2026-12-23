//! R:blocking-work-cannot-be-cancelled, R:async-all-the-way.
use std::{
    future::Future,
    num::NonZeroUsize,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

/// The closure looks at this in its loop.
#[derive(Debug)]
pub struct Stop(CancellationToken);

impl Stop {
    /// True once the caller has gone away, by a timeout too.
    #[must_use]
    pub fn requested(&self) -> bool {
        self.0.is_cancelled()
    }
}

/// The work ended without an answer.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum NoAnswer {
    /// The closure panicked.
    #[error("the blocking work panicked")]
    Panicked,
    /// The runtime is ending.
    #[error("the runtime ended before the blocking work began")]
    Ended,
}

/// Runs blocking work on other threads, at most `limit` at once.
#[derive(Clone, Debug)]
pub struct Blocking(Arc<Semaphore>);

impl Blocking {
    /// Use about the number of cores for computation.
    #[must_use]
    pub fn new(limit: NonZeroUsize) -> Self {
        Self(Arc::new(Semaphore::new(limit.get().min(Semaphore::MAX_PERMITS))))
    }

    /// Dropping this future sets the closure's [`Stop`].
    ///
    /// # Errors
    /// When the closure panicked, or never ran.
    pub async fn run<T: Send + 'static>(&self, work: impl FnOnce(&Stop) -> T + Send + 'static) -> Result<T, NoAnswer> {
        let place = Arc::clone(&self.0).acquire_owned().await.map_err(|_closed| NoAnswer::Ended)?;
        let token = CancellationToken::new();
        let stop = Stop(token.child_token());
        let _on_drop = token.drop_guard();
        #[expect(clippy::disallowed_methods, reason = "the one place: it has a limit and a way to stop")]
        let work = tokio::task::spawn_blocking(move || {
            let _place = place;
            work(&stop)
        });
        work.await.map_err(|e| if e.is_panic() { NoAnswer::Panicked } else { NoAnswer::Ended })
    }
}

/// For tests: fails when one `poll` of the future keeps the thread longer than `limit`, whatever it calls.
#[derive(Debug)]
#[must_use = "futures do nothing unless polled"]
pub struct NeverBlocks<F> {
    limit: Duration,
    inner: Pin<Box<F>>,
}

impl<F: Future> NeverBlocks<F> {
    /// Wraps the future under test.
    pub fn new(limit: Duration, inner: F) -> Self {
        Self { limit, inner: Box::pin(inner) }
    }
}

impl<F: Future> Future for NeverBlocks<F> {
    type Output = F::Output;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let began = Instant::now();
        let answer = self.inner.as_mut().poll(cx);
        let took = began.elapsed();
        assert!(took <= self.limit, "one poll blocked the thread for {took:?}");
        answer
    }
}
