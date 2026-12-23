//! R:bytes-from-outside-never-reach-a-panic.
use std::num::NonZeroUsize;

/// Fewer bytes than the message says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("needs {needed} bytes and {left} are left")]
pub struct Short {
    needed: usize,
    left: usize,
}

/// Reads a message from front to back. No method can panic.
#[derive(Clone, Copy, Debug)]
pub struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    /// Over bytes from outside.
    #[must_use]
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }

    /// The next `n` bytes.
    ///
    /// # Errors
    /// When fewer are left.
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], Short> {
        let (head, rest) = self.0.split_at_checked(n).ok_or(Short { needed: n, left: self.0.len() })?;
        self.0 = rest;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Short> {
        let (head, rest) = self.0.split_first_chunk::<N>().ok_or(Short { needed: N, left: self.0.len() })?;
        self.0 = rest;
        Ok(*head)
    }

    /// One byte.
    ///
    /// # Errors
    /// When none is left.
    pub fn u8(&mut self) -> Result<u8, Short> {
        self.array().map(u8::from_be_bytes)
    }

    /// Two bytes, the high one first.
    ///
    /// # Errors
    /// When fewer are left.
    pub fn u16(&mut self) -> Result<u16, Short> {
        self.array().map(u16::from_be_bytes)
    }

    /// Four bytes, the high one first.
    ///
    /// # Errors
    /// When fewer are left.
    pub fn u32(&mut self) -> Result<u32, Short> {
        self.array().map(u32::from_be_bytes)
    }

    /// An empty `Vec` for `count` items of at least `each` bytes: refused if the message cannot hold them.
    ///
    /// # Errors
    /// When the count promises more than is left.
    pub fn room_for<T>(&self, count: usize, each: NonZeroUsize) -> Result<Vec<T>, Short> {
        let needed = count.saturating_mul(each.get());
        if needed > self.0.len() {
            return Err(Short { needed, left: self.0.len() });
        }
        #[expect(clippy::disallowed_methods, reason = "bounded by the length of the message, three lines above")]
        Ok(Vec::with_capacity(count))
    }
}
