//! `[R:nested-input-has-a-depth-limit]`: a function that calls itself takes a [`Level`] by value, and a
//! deeper one comes only from [`Level::below`], which ends.
//!
//! ```
//! use house_types::depth::{Level, TooDeep};
//! fn nesting(s: &[u8], level: Level) -> Result<usize, TooDeep> {
//!     match s.first() {
//!         Some(b'[') => Ok(1 + nesting(&s[1..], level.below()?)?),
//!         _ => Ok(0),
//!     }
//! }
//! assert_eq!(nesting(b"[[[", Level::with_limit(64)), Ok(3));
//! assert_eq!(nesting(&[b'['; 100_000], Level::with_limit(64)), Err(TooDeep { limit: 64 }));
//! ```
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooDeep {
    pub limit: u16,
}

impl fmt::Display for TooDeep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "nested more than {} levels", self.limit)
    }
}
impl std::error::Error for TooDeep {}

/// Not `Clone` and not `Copy`: a call that gave its level away cannot make a second call with it.
#[derive(Debug)]
pub struct Level {
    left: u16,
    limit: u16,
}

impl Level {
    #[must_use]
    pub fn with_limit(limit: u16) -> Self {
        Self { left: limit, limit }
    }

    /// # Errors
    /// [`TooDeep`] at the limit.
    pub fn below(&self) -> Result<Self, TooDeep> {
        let limit = self.limit;
        let left = self.left.checked_sub(1).ok_or(TooDeep { limit })?;
        Ok(Self { left, limit })
    }
}
