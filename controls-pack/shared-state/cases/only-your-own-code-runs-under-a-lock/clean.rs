use house_types::event_lock::{EventLock, Listener, LockKey};
use std::sync::Arc;
fn main() {
    let Some(mut key) = LockKey::take() else { return };
    let total = Arc::new(EventLock::new(0));
    let again = Arc::clone(&total);
    let l = Listener::new(move |key, n: &u32| again.with(key, |t, _| *t = *n));
    total.with(&mut key, |_, after| after.notify(&l, 5)); // runs after the unlock
    assert_eq!(total.with(&mut key, |t, _| *t), 5);
}
