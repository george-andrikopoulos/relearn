//! Types that hold rules: each module makes one error class not compile, or keeps it
//! behind one function. The `compile_fail` examples are the hit cases, the plain ones the clean cases.
pub mod address;
pub mod atomic_file;
pub mod backoff;
pub mod counted;
pub mod depth;
pub mod event_lock;
pub mod finding;
pub mod folder;
pub mod gate;
pub mod generated;
pub mod key_map;
pub mod money;
pub mod once_map;
pub mod parts;
pub mod progress;
pub mod reply;
pub mod setting;

#[expect(
    clippy::disallowed_types,
    reason = "the one place that names the raw locks"
)]
pub(crate) mod sync {
    #[cfg(loom)]
    pub use loom::sync::{Arc, Condvar, Mutex, MutexGuard, atomic::AtomicUsize};
    #[cfg(not(loom))]
    pub use std::sync::{Arc, Condvar, Mutex, MutexGuard, atomic::AtomicUsize};

    /// A panic in one user leaves the data as it was between two statements; every module here keeps
    /// its data valid at each of those points, so a poisoned lock is still usable.
    pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
        m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
