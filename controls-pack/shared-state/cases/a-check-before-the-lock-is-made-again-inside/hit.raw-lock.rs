//~ want: clippy::disallowed_types
use std::sync::Mutex;
pub fn enter(ready: &Mutex<Option<u32>>, make: fn() -> u32) {
    if ready.lock().is_ok_and(|r| r.is_none()) {
        let made = make();
        if let Ok(mut r) = ready.lock() { *r = Some(made); } // the old answer
    }
}
fn main() {}
