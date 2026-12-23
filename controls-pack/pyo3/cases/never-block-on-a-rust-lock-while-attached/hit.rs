use pyo3::prelude::*;
use std::sync::mpsc::Receiver;
use std::sync::{Condvar, LazyLock, Mutex, Once, OnceLock, RwLock};

static ONCE: OnceLock<u32> = OnceLock::new();
static START: Once = Once::new();
static LAZY: LazyLock<u32> = LazyLock::new(|| 1); // HIT clippy::disallowed_types
static STATE: Mutex<u32> = Mutex::new(0);
static TABLE: RwLock<u32> = RwLock::new(0);
static READY: Condvar = Condvar::new();

#[pyfunction]
fn first() -> u32 {
    START.call_once(|| ()); // HIT clippy::disallowed_methods
    ONCE.get_or_init(|| 1).wrapping_add(*LAZY) // HIT clippy::disallowed_methods
}

#[pyfunction]
fn state() -> Option<u32> {
    let table = TABLE.read().ok()?; // HIT clippy::disallowed_methods
    TABLE.write().ok()?; // HIT clippy::disallowed_methods
    let guard = STATE.lock().ok()?; // HIT clippy::disallowed_methods
    let guard = READY.wait(guard).ok()?; // HIT clippy::disallowed_methods
    Some(guard.wrapping_add(*table))
}

fn next(from: &Receiver<u32>) -> Option<u32> {
    from.recv().ok() // HIT clippy::disallowed_methods
}

#[pyfunction]
fn join() -> Option<u32> {
    let (send, receive) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || send.send(1));
    worker.join().ok()?.ok()?; // HIT clippy::disallowed_methods
    for more in receive.iter() { // HIT clippy::disallowed_methods
        drop(more);
    }
    for more in &receive { // MISSED the loop waits without naming a method
        drop(more);
    }
    next(&receive)
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::{first, join, state};
}
