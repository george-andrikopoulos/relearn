//~ run: the waiter heard nothing
use std::{sync::{Arc, PoisonError}, time::Duration};
fn main() {
    #[allow(clippy::disallowed_types)]
    let cell = Arc::new((std::sync::Mutex::new(None::<u8>), std::sync::Condvar::new()));
    let worker = Arc::clone(&cell);
    let ended = std::thread::spawn(move || {
        let job: Result<u8, ()> = Err(());
        let Ok(v) = job else { return }; // leaves, and tells nobody
        *worker.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(v);
        worker.1.notify_all();
    });
    assert!(ended.join().is_ok());
    let held = cell.0.lock().unwrap_or_else(PoisonError::into_inner);
    let (_held, timed) = cell.1.wait_timeout_while(held, Duration::from_millis(50), |v| v.is_none())
        .unwrap_or_else(PoisonError::into_inner);
    assert!(!timed.timed_out(), "the waiter heard nothing");
}
