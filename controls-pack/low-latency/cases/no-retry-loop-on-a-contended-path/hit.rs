#![deny(clippy::disallowed_methods)]
use std::sync::atomic::{AtomicU64, Ordering::{AcqRel, Acquire, Relaxed}};
static HEAD: AtomicU64 = AtomicU64::new(0);
fn main() {
    let mut seen = HEAD.load(Acquire);
    while let Err(now) = HEAD.compare_exchange_weak(seen, seen + 1, AcqRel, Relaxed) {
        seen = now;
    }
}
