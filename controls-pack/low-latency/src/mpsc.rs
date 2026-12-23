//! A queue for many producers and one consumer, after Dmitry Vyukov. Three rules are in its types:
//! `[R:a-structure-keeps-the-regime-it-was-proved-under]` there is one `Consumer`: it is not `Clone`, not `Sync`,
//! and `pop` takes `&mut self`;
//! `[R:transient-state-is-not-a-terminal-state]` `Pop::Retry` names the window between a producer's two stores;
//! `[R:no-retry-loop-on-a-contended-path]` `push` is one `swap`, whatever the number of producers.
//! It is unbounded and allocates a node for each item, which two other rules forbid on a hot path: it shows the types.
#[cfg(loom)]
use loom::{
    sync::Arc,
    sync::atomic::{AtomicPtr, Ordering::{AcqRel, Acquire, Release}},
};
use std::{cell::Cell, marker::PhantomData, ptr::null_mut};
#[cfg(not(loom))]
use std::{
    sync::Arc,
    sync::atomic::{AtomicPtr, Ordering::{AcqRel, Acquire, Release}},
};

struct Node<T> {
    next: AtomicPtr<Node<T>>,
    value: Option<T>,
}
fn node<T>(value: Option<T>) -> *mut Node<T> {
    Box::into_raw(Box::new(Node { next: AtomicPtr::new(null_mut()), value }))
}
struct Shared<T> {
    head: AtomicPtr<Node<T>>,
    /// Only the consumer touches it.
    tail: Cell<*mut Node<T>>,
}
pub struct Producer<T> {
    shared: Arc<Shared<T>>,
}
// SAFETY: a producer reaches the nodes through `head`, an atomic, and never touches `tail`.
unsafe impl<T: Send> Send for Producer<T> {}
// SAFETY: `push` takes `&self` and changes shared memory only through atomics.
unsafe impl<T: Send> Sync for Producer<T> {}
impl<T> Clone for Producer<T> {
    fn clone(&self) -> Self {
        Producer { shared: self.shared.clone() }
    }
}
/// The one consumer.
pub struct Consumer<T> {
    shared: Arc<Shared<T>>,
    _not_sync: PhantomData<Cell<()>>,
}
// SAFETY: `tail` moves with the consumer, and there is one consumer.
unsafe impl<T: Send> Send for Consumer<T> {}

#[must_use = "Retry is not Empty: a consumer that parks on it can sleep beside an item"]
#[derive(Debug, PartialEq, Eq)]
pub enum Pop<T> {
    Item(T),
    /// Nothing was pushed. The consumer may park.
    Empty,
    /// A producer is between its two stores: look again, and do not park.
    Retry,
}

#[must_use]
pub fn channel<T>() -> (Producer<T>, Consumer<T>) {
    let stub = node(None);
    let shared = Arc::new(Shared { head: AtomicPtr::new(stub), tail: Cell::new(stub) });
    (Producer { shared: shared.clone() }, Consumer { shared, _not_sync: PhantomData })
}
impl<T> Producer<T> {
    pub fn push(&self, value: T) {
        let n = node(Some(value));
        let prev = self.shared.head.swap(n, AcqRel);
        // SAFETY: the consumer frees a node only after it has read `next`, which only this thread writes.
        unsafe { (*prev).next.store(n, Release) };
    }
}
impl<T> Consumer<T> {
    pub fn pop(&mut self) -> Pop<T> {
        let tail = self.shared.tail.get();
        // SAFETY: `tail` is a live node that only this consumer frees; `next` pairs with the Release in `push`.
        unsafe {
            let next = (*tail).next.load(Acquire);
            if next.is_null() {
                return if self.shared.head.load(Acquire) == tail { Pop::Empty } else { Pop::Retry };
            }
            let value = (*next).value.take();
            self.shared.tail.set(next);
            drop(Box::from_raw(tail));
            match value {
                Some(v) => Pop::Item(v),
                None => unreachable!("only the first node is empty, and it is never a `next`"),
            }
        }
    }
}
impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        let mut n = self.tail.get();
        while !n.is_null() {
            // SAFETY: no producer and no consumer is left, and the walk from `tail` reaches each node once.
            n = unsafe { Box::from_raw(n) }.next.load(Acquire);
        }
    }
}
