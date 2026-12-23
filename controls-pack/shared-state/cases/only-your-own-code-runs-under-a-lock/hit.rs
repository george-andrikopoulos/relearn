//~ want: E0599
use house_types::event_lock::{EventLock, Listener, LockKey};
fn main() {
    let Some(mut key) = LockKey::take() else { return };
    let m = EventLock::new(vec![Listener::new(|_, _: &u32| {})]);
    m.with(&mut key, |s, _| s[0].call(&5)); // somebody else's code, under the lock
}
