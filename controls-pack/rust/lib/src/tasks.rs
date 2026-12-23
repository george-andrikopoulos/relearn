//! R:a-spawned-task-has-an-owner, R:a-fan-out-has-a-limit, R:a-spawned-task-loses-its-context,
//! R:shutdown-waits-for-what-was-started. `clippy.toml` bans every other way to spawn.
use std::{error::Error, fmt, future::Future, num::NonZeroUsize, sync::Arc, time::Duration};
use tokio::{sync::Semaphore, task::JoinSet, time::timeout};
use tokio_util::sync::CancellationToken;
use tracing::Instrument as _;

/// How a task ended, when it did not end well.
#[derive(Debug)]
#[non_exhaustive]
pub enum Ended {
    /// It returned this error.
    Failed(Box<dyn Error + Send + Sync>),
    /// It panicked.
    Panicked,
    /// It was dropped at an `.await`, because its owner was.
    Stopped,
}

type Report = Arc<dyn Fn(&'static str, Ended) + Send + Sync>;

/// Tasks that end with their owner. Dropping it aborts them; `finish` waits for them.
#[must_use = "dropping this aborts its tasks: call finish"]
pub struct Tasks {
    running: JoinSet<()>,
    room: Arc<Semaphore>,
    stop: CancellationToken,
    report: Report,
}

impl fmt::Debug for Tasks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tasks").field("running", &self.running.len()).finish_non_exhaustive()
    }
}

/// Tells the owner unless the task ended well: also when it is dropped or unwinds.
struct Watch {
    name: &'static str,
    report: Report,
    told: bool,
}

impl Watch {
    fn end(mut self, end: Option<Ended>) {
        self.told = true;
        if let Some(end) = end {
            (self.report)(self.name, end);
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if !self.told {
            (self.report)(self.name, if std::thread::panicking() { Ended::Panicked } else { Ended::Stopped });
        }
    }
}

/// Some tasks did not end in time, and were aborted.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("{left} tasks were still running after {grace:?}")]
pub struct LeftOver {
    left: usize,
    grace: Duration,
}

impl Tasks {
    /// At most `limit` at once. `report` hears of each task that did not end well.
    pub fn new(limit: NonZeroUsize, report: impl Fn(&'static str, Ended) + Send + Sync + 'static) -> Self {
        Self {
            running: JoinSet::new(),
            room: Arc::new(Semaphore::new(limit.get().min(Semaphore::MAX_PERMITS))),
            stop: CancellationToken::new(),
            report: Arc::new(report),
        }
    }

    /// Waits for room, then starts `work` in the current tracing span. `work` receives the token that says stop.
    pub async fn spawn<F, E>(&mut self, name: &'static str, work: impl FnOnce(CancellationToken) -> F)
    where
        F: Future<Output = Result<(), E>> + Send + 'static,
        E: Into<Box<dyn Error + Send + Sync>>,
    {
        while self.running.try_join_next().is_some() {}
        let Ok(place) = Arc::clone(&self.room).acquire_owned().await else {
            return; // the semaphore is private and is never closed
        };
        let watch = Watch { name, report: Arc::clone(&self.report), told: false };
        let work = work(self.stop.child_token());
        let task = async move {
            let _place = place;
            let watch = watch;
            let end = work.await.err().map(|error| Ended::Failed(error.into()));
            watch.end(end);
        };
        #[expect(clippy::disallowed_methods, reason = "the one place that spawns: it has a place, an owner and a span")]
        let _handle: tokio::task::AbortHandle = self.running.spawn(task.in_current_span());
    }

    /// Asks every task to stop and waits for them.
    ///
    /// # Errors
    /// When some had to be aborted after `grace`.
    pub async fn finish(mut self, grace: Duration) -> Result<(), LeftOver> {
        self.stop.cancel();
        let all = async { while self.running.join_next().await.is_some() {} };
        if timeout(grace, all).await.is_ok() {
            return Ok(());
        }
        Err(LeftOver { left: self.running.len(), grace })
    }
}
