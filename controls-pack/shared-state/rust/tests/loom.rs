//! `RUSTFLAGS="--cfg loom" cargo test --release --test loom`: every interleaving, not a lucky one.
#![cfg(loom)]
#![allow(clippy::arithmetic_side_effects, reason = "small counts")]
use house_types::{counted::Pool, gate::Gate, once_map::OnceMap};
use loom::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

#[test]
fn the_count_covers_what_can_be_seen() {
    loom::model(|| {
        let pool = Arc::new(Pool::new());
        let p = Arc::clone(&pool);
        let other = thread::spawn(move || {
            if let Some(item) = p.pop() {
                assert!(p.len() >= 1);
                drop(item);
            }
        });
        pool.push(pool.count(7));
        other.join().unwrap();
        assert!(pool.len() <= 1);
    });
}

/// The usual order. The model must reach the bad interleaving, so this test wants to see it. (It notes
/// the wrap instead of panicking: a panic inside loom 0.7 overflows its small stack on Windows.)
#[test]
fn push_then_count_goes_below_zero() {
    static WRAPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    loom::model(|| {
        let s = Arc::new((Mutex::new(Vec::new()), AtomicUsize::new(0)));
        let s2 = Arc::clone(&s);
        let other = thread::spawn(move || {
            if s2.0.lock().unwrap().pop().is_some() && s2.1.fetch_sub(1, Ordering::AcqRel) == 0 {
                WRAPPED.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        });
        s.0.lock().unwrap().push(7);
        s.1.fetch_add(1, Ordering::AcqRel);
        other.join().unwrap();
    });
    assert!(WRAPPED.load(std::sync::atomic::Ordering::SeqCst));
}

#[test]
fn one_make_in_every_interleaving() {
    loom::model(|| {
        let s = Arc::new((OnceMap::new(), AtomicUsize::new(0)));
        let s2 = Arc::clone(&s);
        let get = |s: &(OnceMap<u8, usize>, AtomicUsize)| {
            s.0.get_or_insert_with(1, || s.1.fetch_add(1, Ordering::SeqCst))
                .0
        };
        let other = thread::spawn(move || get(&s2));
        assert_eq!(
            (get(&s), other.join().unwrap(), s.1.load(Ordering::SeqCst)),
            (0, 0, 1)
        );
    });
}

/// loom fails a run in which the waiter sleeps and nobody is left to wake it.
#[test]
fn a_change_is_never_slept_through() {
    loom::model(|| {
        let gate = Arc::new(Gate::new(0));
        let g = Arc::clone(&gate);
        let other = thread::spawn(move || g.change(|n| *n += 1));
        assert_eq!(gate.wait_for(|n| (*n == 1).then_some(*n)), 1);
        other.join().unwrap();
    });
}
