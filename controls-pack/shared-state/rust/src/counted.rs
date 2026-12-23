//! `[R:a-state-is-recorded-before-it-is-announced]`: only a counted item can enter the pool, so the
//! count is never below what others can see. The count goes down when the item does.
//!
//! ```
//! let pool = house_types::counted::Pool::new();
//! pool.push(pool.count("conn"));
//! assert_eq!(pool.len(), 1);
//! drop(pool.pop());
//! assert_eq!(pool.len(), 0);
//! ```
//! Announcing an item that was not counted does not compile:
//! ```compile_fail,E0308
//! let pool = house_types::counted::Pool::new();
//! pool.push("conn");
//! ```
#![expect(
    clippy::disallowed_types,
    reason = "the lock is private, and no foreign code runs under it"
)]
use crate::sync::{Arc, AtomicUsize, Mutex, lock};
use std::{ops::Deref, sync::atomic::Ordering};

/// An item that is in the count for as long as it lives.
#[must_use]
pub struct Counted<T> {
    item: T,
    count: Arc<AtomicUsize>,
}

impl<T> Deref for Counted<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.item
    }
}

impl<T> Drop for Counted<T> {
    fn drop(&mut self) {
        let before = self.count.fetch_sub(1, Ordering::AcqRel);
        debug_assert!(before > 0, "the count went below zero");
    }
}

pub struct Pool<T> {
    ready: Mutex<Vec<Counted<T>>>,
    count: Arc<AtomicUsize>,
}

impl<T> Default for Pool<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Pool<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            ready: Mutex::new(Vec::new()),
            count: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// The record.
    pub fn count(&self, item: T) -> Counted<T> {
        self.count.fetch_add(1, Ordering::AcqRel);
        Counted {
            item,
            count: Arc::clone(&self.count),
        }
    }

    /// The announcement.
    pub fn push(&self, item: Counted<T>) {
        lock(&self.ready).push(item);
    }

    pub fn pop(&self) -> Option<Counted<T>> {
        lock(&self.ready).pop()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.count.load(Ordering::Acquire)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
