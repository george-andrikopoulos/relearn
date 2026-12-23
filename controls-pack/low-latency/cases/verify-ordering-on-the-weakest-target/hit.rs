//! Built with --cfg loom. Copy it for each pair in the design, with the production orderings.
use loom::{sync::{Arc, atomic::{AtomicBool, AtomicU32, Ordering::{Acquire, Relaxed}}}, thread};
fn main() {
    loom::model(|| {
        let s = Arc::new((AtomicU32::new(0), AtomicBool::new(false)));
        let w = s.clone();
        let t = thread::spawn(move || {
            w.0.store(7, loom::sync::atomic::Ordering::Relaxed);
            w.1.store(true, Relaxed); // pairs with the Acquire below
        });
        if s.1.load(Acquire) {
            assert_eq!(s.0.load(loom::sync::atomic::Ordering::Relaxed), 7, "published before it was written");
        }
        t.join().expect("the writer does not panic");
    });
}
