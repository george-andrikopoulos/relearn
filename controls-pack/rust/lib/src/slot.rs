//! R:a-refcell-borrow-ends-before-other-code-runs.
use std::{cell::Cell, fmt};

/// A value on one thread that other code may change while you use it. Nothing is lent, so nothing is "already borrowed".
#[derive(Default)]
pub struct Slot<T>(Cell<Option<T>>);

impl<T> fmt::Debug for Slot<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Slot(..)")
    }
}

/// Gives the value back at the end, also after a panic, unless a newer one has come.
struct PutBack<'a, T>(&'a Cell<Option<T>>, Option<T>);

impl<T> Drop for PutBack<'_, T> {
    fn drop(&mut self) {
        if let Some(newer) = self.0.replace(self.1.take()) {
            drop(self.0.replace(Some(newer)));
        }
    }
}

impl<T> Slot<T> {
    /// Around a value.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self(Cell::new(Some(value)))
    }

    /// Takes the value out. Code that runs meanwhile finds `None`.
    #[must_use]
    pub const fn take(&self) -> Option<T> {
        self.0.replace(None)
    }

    /// Puts a value in and returns the old one.
    #[must_use = "the old value is dropped here, and its Drop may use this slot"]
    pub const fn put(&self, value: T) -> Option<T> {
        self.0.replace(Some(value))
    }

    /// Runs `f` on the value, which is out of the slot meanwhile: `f` may use the slot, and finds it empty.
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let mut held = PutBack(&self.0, self.take());
        held.1.as_mut().map(f)
    }
}
