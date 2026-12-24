//! Built with --cfg loom. The item is found in every interleaving, with one producer and with two.
//! The sleeper is not the thread that joins: loom 0.7.3 panics when an unpark reaches a thread inside `join`.
use loom::{sync::{Arc, Mutex, atomic::{AtomicU32, Ordering::{Acquire, Release}}}, thread};
fn main() {
    let mut b = loom::model::Builder::new();
    b.preemption_bound = Some(3); // two producers take minutes without a bound
    for producers in 1..=2u32 {
        b.check(move || {
            let slots = Arc::new([AtomicU32::new(0), AtomicU32::new(0)]);
            let given = Arc::new(Mutex::new(None));
            let (s, g) = (slots.clone(), given.clone());
            let consumer = thread::spawn(move || {
                let (mut me, waker) = hot_path::wake::sleeper();
                *g.lock().expect("no panic") = Some(waker);
                for i in 0..producers {
                    assert_eq!(me.wait(|| Some(s[i as usize].load(Acquire)).filter(|v| *v != 0)), i + 1);
                }
            });
            let threads: Vec<_> = (0..producers).map(|i| {
                let (s, g) = (slots.clone(), given.clone());
                thread::spawn(move || {
                    s[i as usize].store(i + 1, Release);
                    let waker = g.lock().expect("no panic").clone();
                    if let Some(w) = waker {
                        w.wake_if_asleep(); // no waker yet: the consumer has not looked for the first time
                    }
                })
            }).collect();
            for t in threads {
                t.join().expect("a producer does not panic");
            }
            consumer.join().expect("the consumer does not panic");
        });
    }
}
