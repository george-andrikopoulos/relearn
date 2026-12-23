#![deny(clippy::disallowed_methods)]
use hot_path::queue::{OnFull, Pushed, bounded};
use std::num::NonZeroUsize;
fn main() {
    let q = bounded(NonZeroUsize::MIN, OnFull::Reject);
    assert_eq!(q.push(1), Pushed::Kept);
    assert_eq!(q.push(2), Pushed::Refused(2));
    let q = bounded(NonZeroUsize::MIN, OnFull::DropOldest);
    assert_eq!(q.push(1), Pushed::Kept);
    assert_eq!(q.push(2), Pushed::Displaced(1));
    assert_eq!(q.pop(), Some(2));
}
