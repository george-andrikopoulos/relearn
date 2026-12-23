//! `[R:a-queue-without-a-bound-has-no-overload-behaviour]` A queue that cannot be made without saying what it does when full.
use std::{
    collections::VecDeque,
    num::NonZeroUsize,
    sync::{Condvar, Mutex, PoisonError},
};

/// There is no default: the caller of `bounded` must choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnFull {
    /// Backpressure: the producer waits.
    Block,
    /// Market data, sensors: a stale item is worth less than a new one.
    DropOldest,
    DropNewest,
    /// Orders: the caller is told, and decides.
    Reject,
}

#[must_use = "a refused or displaced item is gone unless this is read"]
#[derive(Debug, PartialEq, Eq)]
pub enum Pushed<T> {
    Kept,
    /// It was kept, and this older item was dropped for it.
    Displaced(T),
    /// It was not kept.
    Refused(T),
}

pub struct Bounded<T> {
    items: Mutex<VecDeque<T>>,
    room: Condvar,
    capacity: NonZeroUsize,
    on_full: OnFull,
}
#[must_use]
pub fn bounded<T>(capacity: NonZeroUsize, on_full: OnFull) -> Bounded<T> {
    Bounded { items: Mutex::new(VecDeque::with_capacity(capacity.get())), room: Condvar::new(), capacity, on_full }
}
impl<T> Bounded<T> {
    pub fn push(&self, item: T) -> Pushed<T> {
        let mut q = self.items.lock().unwrap_or_else(PoisonError::into_inner);
        if q.len() == self.capacity.get() {
            match self.on_full {
                OnFull::DropNewest | OnFull::Reject => return Pushed::Refused(item),
                OnFull::DropOldest => {
                    let old = q.pop_front();
                    q.push_back(item);
                    return old.map_or(Pushed::Kept, Pushed::Displaced);
                }
                OnFull::Block => {
                    let full = |q: &mut VecDeque<T>| q.len() == self.capacity.get();
                    q = self.room.wait_while(q, full).unwrap_or_else(PoisonError::into_inner);
                }
            }
        }
        q.push_back(item);
        Pushed::Kept
    }
    pub fn pop(&self) -> Option<T> {
        let x = self.items.lock().unwrap_or_else(PoisonError::into_inner).pop_front();
        self.room.notify_one();
        x
    }
}
