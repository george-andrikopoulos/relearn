//! `[R:money-is-not-a-float]`: an amount in whole minor units, with no float in and no division.
//!
//! ```
//! use {house_types::money::Money, std::num::NonZeroU32};
//! let total: Money = "10.00".parse()?;
//! let parts = total.split(NonZeroU32::new(3).expect("three is not zero"));
//! assert_eq!(parts.iter().map(ToString::to_string).collect::<Vec<_>>(), ["3.34", "3.33", "3.33"]);
//! # Ok::<(), house_types::money::MoneyError>(())
//! ```
#![expect(
    clippy::arithmetic_side_effects,
    reason = "split: the divisor is above zero and a part is not larger than the whole; parse: i128"
)]
use std::{fmt, num::NonZeroU32, str::FromStr};

const MINOR_PER_MAJOR: u64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyError {
    NotAnAmount,
    TooLarge,
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAnAmount => "not an amount with exactly two decimals",
            Self::TooLarge => "the amount does not fit",
        })
    }
}
impl std::error::Error for MoneyError {}

/// Two decimals, one currency. A second currency is a second type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(i64);

impl Money {
    #[must_use]
    pub const fn from_minor(minor: i64) -> Self {
        Self(minor)
    }

    /// `None` when the sum does not fit.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    /// The only way to divide: every minor unit goes to one part, the first parts get the rest.
    #[must_use]
    pub fn split(self, parts: NonZeroU32) -> Vec<Self> {
        let n = i64::from(parts.get());
        let (each, rest) = (self.0 / n, self.0 % n);
        (0..n)
            .map(|i| Self(each + if i < rest.abs() { rest.signum() } else { 0 }))
            .collect()
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let minor = self.0.unsigned_abs();
        write!(
            f,
            "{sign}{}.{:02}",
            minor / MINOR_PER_MAJOR,
            minor % MINOR_PER_MAJOR
        )
    }
}

impl FromStr for Money {
    type Err = MoneyError;
    fn from_str(s: &str) -> Result<Self, MoneyError> {
        let (sign, digits) = s.strip_prefix('-').map_or((1, s), |rest| (-1, rest));
        let (major, minor) = digits.split_once('.').ok_or(MoneyError::NotAnAmount)?;
        let only_digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        if !only_digits(major) || !only_digits(minor) || minor.len() != 2 {
            return Err(MoneyError::NotAnAmount);
        }
        let all: i128 = format!("{major}{minor}")
            .parse()
            .map_err(|_| MoneyError::TooLarge)?;
        i64::try_from(sign * all)
            .map(Self)
            .map_err(|_| MoneyError::TooLarge)
    }
}
