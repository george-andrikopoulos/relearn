//~ want: clippy::disallowed_types
use std::sync::Condvar;
pub fn cancel(changed: &Condvar) { changed.notify_all(); }
fn main() {}
