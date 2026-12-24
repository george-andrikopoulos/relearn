//! Built with --cfg loom. Both fences, and no second look at the work.
use loom::{sync::{Arc, atomic::{AtomicBool, Ordering::{Acquire, Relaxed, Release, SeqCst}, fence}}, thread};
fn main() {
    loom::model(|| {
        let s = Arc::new((AtomicBool::new(false), AtomicBool::new(false))); // work, asleep
        let (w, consumer) = (s.clone(), thread::current());
        let t = thread::spawn(move || {
            w.0.store(true, Release);
            fence(SeqCst);
            if w.1.load(Acquire) {
                consumer.unpark();
            }
        });
        while !s.0.load(Acquire) {
            s.1.store(true, Release);
            fence(SeqCst);
            thread::park();
        }
        t.join().expect("the producer does not panic");
        fence(SeqCst);
        let _ = Relaxed;
    });
}
