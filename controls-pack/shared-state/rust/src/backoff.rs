//! `[R:a-wait-is-capped-before-it-grows]`: a wait that cannot leave `first..=cap`, at any attempt.
//!
//! ```
//! use {house_types::backoff::Backoff, std::time::Duration};
//! let b = Backoff::new(Duration::from_millis(100), Duration::from_secs(30))?;
//! assert_eq!(b.delay(0).get(), Duration::from_millis(100));
//! assert_eq!(b.delay(u32::MAX).get(), Duration::from_secs(30));
//! # Ok::<(), house_types::backoff::BackoffError>(())
//! ```
//! A sleep that takes a [`Delay`] cannot be given a number that somebody multiplied:
//! ```compile_fail,E0423
//! use {house_types::backoff::Delay, std::time::Duration};
//! let d = Delay(Duration::from_millis(100) * 3); // the field is private
//! ```
use std::{fmt, time::Duration};

const NANOS_PER_SEC: u128 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackoffError {
    ZeroFirst,
    FirstAboveCap { first: Duration, cap: Duration },
}

impl fmt::Display for BackoffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroFirst => f.write_str("the first wait is zero, so every wait is zero"),
            Self::FirstAboveCap { first, cap } => write!(f, "first {first:?} is above cap {cap:?}"),
        }
    }
}
impl std::error::Error for BackoffError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
    first: Duration,
    cap: Duration,
}

/// A wait that came out of a [`Backoff`]. Let the function that sleeps take this and not a `Duration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[must_use]
pub struct Delay(Duration);

impl Delay {
    #[must_use]
    pub fn get(self) -> Duration {
        self.0
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the one sleep, and its length is capped"
    )]
    pub fn sleep(self) {
        std::thread::sleep(self.0);
    }
}

impl Backoff {
    /// # Errors
    /// When `first` is zero or above `cap`.
    pub fn new(first: Duration, cap: Duration) -> Result<Self, BackoffError> {
        if first.is_zero() {
            return Err(BackoffError::ZeroFirst);
        }
        if first > cap {
            return Err(BackoffError::FirstAboveCap { first, cap });
        }
        Ok(Self { first, cap })
    }

    /// `min(first * 2^attempt, cap)`, exactly, for every `u32`.
    pub fn delay(&self, attempt: u32) -> Delay {
        // checked_shl refuses 128 and more; the product check refuses what does not fit.
        let grown = 1u128
            .checked_shl(attempt)
            .and_then(|f| self.first.as_nanos().checked_mul(f));
        Delay(match grown {
            Some(nanos) if nanos < self.cap.as_nanos() => from_nanos(nanos),
            _ => self.cap,
        })
    }
}

fn from_nanos(nanos: u128) -> Duration {
    let secs = u64::try_from(nanos / NANOS_PER_SEC).expect("below a cap that is itself a Duration");
    let rest = u32::try_from(nanos % NANOS_PER_SEC).expect("a remainder of 10^9 fits in u32");
    Duration::new(secs, rest)
}
