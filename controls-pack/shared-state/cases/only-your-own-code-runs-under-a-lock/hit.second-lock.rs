//~ want: E0499
use house_types::event_lock::{EventLock, LockKey};
fn main() {
    let Some(mut key) = LockKey::take() else { return };
    let (a, b) = (EventLock::new(1), EventLock::new(2));
    a.with(&mut key, |_, _| b.with(&mut key, |_, _| ()));
}
