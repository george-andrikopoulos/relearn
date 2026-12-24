//! `[R:a-count-of-zero-ends-the-loop]`: an offset that only a count above zero can move, for the loops that
//! `write_all` and `read_exact` do not fit. `[R:the-last-block-can-be-full]`: the ranges of the blocks of a length.
//!
//! ```
//! use house_types::progress::Progress;
//! let data = b"some bytes";
//! let mut done = Progress::of(data.len());
//! while let Some(left) = done.left() {
//!     let n = data[left].len().min(4);      // w.write(&data[left])?
//!     done.advance(n)?;                     // zero is an error here
//! }
//! assert!(Progress::of(3).advance(0).is_err());
//! # Ok::<(), std::io::Error>(())
//! ```
//! There is no way to add a count without the answer for zero:
//! ```compile_fail,E0616
//! # use house_types::progress::Progress;
//! let mut done = Progress::of(10);
//! done.at += 0;
//! ```
//! The blocks of a length that fills the last one exactly:
//! ```
//! use house_types::progress::blocks;
//! let four = 4.try_into()?;
//! assert_eq!(blocks(8, four).collect::<Vec<_>>(), [0..4, 4..8]);
//! assert_eq!(blocks(7, four).collect::<Vec<_>>(), [0..4, 4..7]);
//! assert_eq!(blocks(0, four).count(), 0);     // a service that wants one empty block needs a line of its own
//! # Ok::<(), std::num::TryFromIntError>(())
//! ```
use std::{io, num::NonZeroUsize, ops::Range};

#[derive(Debug)]
pub struct Progress {
    at: usize,
    end: usize,
}

impl Progress {
    #[must_use]
    pub fn of(end: usize) -> Self {
        Self { at: 0, end }
    }

    /// What is still to do. `None` when all is done.
    #[must_use]
    pub fn left(&self) -> Option<Range<usize>> {
        (self.at < self.end).then_some(self.at..self.end)
    }

    /// # Errors
    /// `WriteZero` when the call took or gave nothing, and `InvalidData` when it names more than was left.
    pub fn advance(&mut self, count: usize) -> io::Result<()> {
        let count = NonZeroUsize::new(count).ok_or(io::ErrorKind::WriteZero)?;
        let at = self
            .at
            .checked_add(count.get())
            .filter(|at| *at <= self.end);
        self.at = at.ok_or(io::ErrorKind::InvalidData)?;
        Ok(())
    }
}

/// The ranges of `len` in blocks of `size`, the end not included. The last one can be full, and none is empty.
pub fn blocks(len: usize, size: NonZeroUsize) -> impl Iterator<Item = Range<usize>> {
    (0..len)
        .step_by(size.get())
        .map(move |at| at..at.saturating_add(size.get()).min(len))
}
