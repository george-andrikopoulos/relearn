//! `[R:a-sleeper-looks-again-after-it-says-it-sleeps]` A producer that wakes only a consumer who sleeps. Both fences and
//! the second look are inside, and the sleeper has no way to park without giving the closure that looks.
#[cfg(loom)]
use loom::{
    sync::{Arc, atomic::{AtomicBool, Ordering::{Relaxed, SeqCst}, fence}},
    thread::{self, Thread},
};
use std::marker::PhantomData;
#[cfg(not(loom))]
use std::{
    sync::{Arc, atomic::{AtomicBool, Ordering::{Relaxed, SeqCst}, fence}},
    thread::{self, Thread},
};

/// The consumer's half. It belongs to the thread that made it, so it is not `Send`.
pub struct Sleeper {
    asleep: Arc<AtomicBool>,
    _this_thread: PhantomData<*const ()>,
}
/// A producer's half.
#[derive(Clone)]
pub struct Waker {
    asleep: Arc<AtomicBool>,
    sleeper: Thread,
}

/// Call it on the thread that will sleep.
#[must_use]
pub fn sleeper() -> (Sleeper, Waker) {
    let asleep = Arc::new(AtomicBool::new(false));
    (Sleeper { asleep: asleep.clone(), _this_thread: PhantomData }, Waker { asleep, sleeper: thread::current() })
}

impl Sleeper {
    /// Returns what `take` finds, and sleeps while it finds nothing. `take` runs again after every step that another
    /// thread can race with. It must acquire the item it finds.
    pub fn wait<T>(&mut self, mut take: impl FnMut() -> Option<T>) -> T {
        loop {
            if let Some(v) = take() {
                return v;
            }
            self.asleep.store(true, Relaxed);
            fence(SeqCst); // pairs with the fence in wake_if_asleep: one of the two sides sees the other
            let found = take();
            if found.is_none() {
                thread::park(); // an unpark that came first is remembered
            }
            self.asleep.store(false, Relaxed);
            if let Some(v) = found {
                return v;
            }
        }
    }
}
impl Waker {
    /// Call it after the item is published with a release store. It costs a fence, and a system call only for a sleeper.
    pub fn wake_if_asleep(&self) {
        fence(SeqCst);
        if self.asleep.load(Relaxed) {
            self.sleeper.unpark();
        }
    }
}
