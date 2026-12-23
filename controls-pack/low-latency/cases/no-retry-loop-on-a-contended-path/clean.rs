#![deny(clippy::disallowed_methods)]
use std::sync::atomic::{AtomicU64, Ordering::AcqRel};
static HEAD: AtomicU64 = AtomicU64::new(0);
fn main() {
    HEAD.fetch_add(1, AcqRel);
}
