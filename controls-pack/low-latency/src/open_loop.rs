//! `[R:no-coordinated-omission]` Latency from the time a request was due, which only the schedule can say.
use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};

/// The time one request was due. Only a `Schedule` makes one, and it does not wait for the last answer.
#[derive(Clone, Copy, Debug)]
pub struct Due(Instant);

#[derive(Debug)]
pub struct Schedule {
    start: Instant,
    per_second: NonZeroU32,
    next: u32,
}
impl Schedule {
    #[must_use]
    pub fn at(per_second: NonZeroU32) -> Self {
        Schedule { start: Instant::now(), per_second, next: 0 }
    }
    /// Waits for the next due time. When the generator is late it returns at once, with the time it was due.
    pub fn wait(&mut self) -> Due {
        let due = self.start + Duration::from_secs(1) * self.next / self.per_second.get();
        self.next += 1;
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
        Due(due)
    }
}

/// Takes a `Due` and nothing else, so a closed-loop generator has nothing to give it.
#[derive(Debug, Default)]
pub struct Recorder {
    late: Vec<Duration>,
}
impl Recorder {
    pub fn answered(&mut self, due: Due) {
        self.late.push(Instant::now().saturating_duration_since(due.0));
    }
    /// How many requests took longer than `limit`, of how many.
    #[must_use]
    pub fn over(&self, limit: Duration) -> (usize, usize) {
        (self.late.iter().filter(|d| **d > limit).count(), self.late.len())
    }
}
