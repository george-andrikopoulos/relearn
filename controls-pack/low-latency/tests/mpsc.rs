//! `RUSTFLAGS="--cfg loom" cargo test --release --test mpsc`: the queue in every interleaving loom tries.
#![cfg(loom)]
use hot_path::mpsc::{Pop, channel};
use loom::thread;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[test]
fn an_item_is_never_lost_and_the_window_is_seen() {
    static WINDOW: AtomicU32 = AtomicU32::new(0);
    loom::model(|| {
        let (tx, mut rx) = channel();
        let other = tx.clone();
        let a = thread::spawn(move || other.push(1));
        let b = thread::spawn(move || tx.push(2));
        let mut sum = 0;
        match rx.pop() {
            Pop::Item(v) => sum += v,
            Pop::Retry => {
                WINDOW.fetch_add(1, Relaxed);
            }
            Pop::Empty => {}
        }
        a.join().unwrap();
        b.join().unwrap();
        while let Pop::Item(v) = rx.pop() {
            sum += v;
        }
        assert_eq!(sum, 3);
    });
    assert!(WINDOW.load(Relaxed) > 0);
}
