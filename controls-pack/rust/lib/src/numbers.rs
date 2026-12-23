//! R:parse-wide-then-range-check, R:a-comparator-is-a-total-order, R:an-unsigned-subtraction-checks-first.
use std::{cmp::Ordering, fmt::Display, num::IntErrorKind, ops::RangeInclusive};

/// Why a number was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum NumberError {
    /// Not digits.
    #[error("{text:?} is not a number")]
    NotANumber {
        /// What was there.
        text: String,
    },
    /// A number, and not one of these.
    #[error("{text} is not in {allowed}")]
    OutOfRange {
        /// The number as written.
        text: String,
        /// The range.
        allowed: String,
    },
}

/// Parses a whole number and says which of the two was wrong. The range is part of the call.
///
/// # Errors
/// `NotANumber` for text, `OutOfRange` for every number outside `allowed`, however long.
pub fn parse_in<T>(text: &str, allowed: &RangeInclusive<T>) -> Result<T, NumberError>
where
    T: TryFrom<i128> + PartialOrd + Display,
{
    let outside = || NumberError::OutOfRange {
        text: text.to_owned(),
        allowed: format!("{}..={}", allowed.start(), allowed.end()),
    };
    match text.parse::<i128>() {
        Ok(wide) => T::try_from(wide).ok().filter(|n| allowed.contains(n)).ok_or_else(outside),
        Err(e) if matches!(e.kind(), IntErrorKind::PosOverflow | IntErrorKind::NegOverflow) => Err(outside()),
        Err(_no_digits) => Err(NumberError::NotANumber { text: text.to_owned() }),
    }
}

/// A number that can be sorted: NaN is refused once.
#[derive(Clone, Copy, Debug)]
pub struct Score(f64);

impl Score {
    /// `None` for NaN. Both zeros become one.
    #[must_use]
    pub fn new(value: f64) -> Option<Self> { // money-scan: measured
        (!value.is_nan()).then_some(Self(if value == 0.0 { 0.0 } else { value }))
    }
}
impl Ord for Score {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}
impl PartialOrd for Score {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Score {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Score {}

/// A width. It has no `-`, so what is left when `used` is larger is decided here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Columns(usize);

impl Columns {
    /// From a count.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self(count)
    }
    /// What is left, and nothing if `used` is more.
    #[must_use]
    pub const fn left_after(self, used: Self) -> Self {
        Self(self.0.saturating_sub(used.0))
    }
}
