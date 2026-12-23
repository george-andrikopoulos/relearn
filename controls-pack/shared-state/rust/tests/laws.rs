//! Each law runs twice: over the control, where it holds, and over the usual way to write it, where the
//! test passes only if the law finds the planted bug.
#![cfg(not(loom))]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "each law also runs over the usual way to write it, which needs the raw calls"
)]
#![allow(clippy::arithmetic_side_effects, reason = "u128 sums of capped values")]
use house_types::{
    atomic_file::{Staged, write_marker},
    backoff::Backoff,
    event_lock::{EventLock, Listener, LockKey},
    once_map::OnceMap,
    reply::{NoAnswer, Reply, reply},
};
use proptest::{
    prelude::*,
    test_runner::{TestCaseError, TestRunner},
};
use std::{
    io::Write as _,
    sync::{
        Arc, Barrier, Condvar, Mutex,
        atomic::{AtomicU32, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

type Wait = fn(Duration, Duration, u32) -> Duration;

fn durations() -> impl Strategy<Value = Duration> {
    prop_oneof![
        (any::<u64>(), 0..1_000_000_000u32).prop_map(|(s, n)| Duration::new(s, n)),
        (1..u64::MAX).prop_map(Duration::from_nanos),
        (1..100_000u64).prop_map(Duration::from_micros),
        Just(Duration::MAX),
    ]
}

fn backoff_law(wait: Wait) -> Result<(), String> {
    let mut runner = TestRunner::new(ProptestConfig {
        cases: 20_000,
        failure_persistence: None,
        ..Default::default()
    });
    let attempts = prop_oneof![any::<u32>(), 0..140u32];
    runner
        .run(&(durations(), durations(), attempts), |(a, b, n)| {
            let (first, cap) = (a.min(b), a.max(b));
            prop_assume!(!first.is_zero());
            let got = wait(first, cap, n);
            prop_assert!(
                first <= got && got <= cap,
                "{first:?} {cap:?} {n} -> {got:?}"
            );
            // the exact value, from doubling step by step
            let mut exact = first.as_nanos();
            for _ in 0..n.min(200) {
                exact = (exact * 2).min(cap.as_nanos());
            }
            prop_assert_eq!(got.as_nanos(), exact);
            Ok(())
        })
        .map_err(|e| e.to_string())
}

#[test]
fn backoff_is_the_capped_double_for_every_input() {
    backoff_law(|f, c, n| Backoff::new(f, c).unwrap().delay(n).get()).unwrap();
}

#[test]
fn the_law_finds_a_shift_that_wraps() {
    let bug = |f: Duration, c: Duration, n: u32| {
        Duration::from_nanos(
            u64::try_from(f.as_nanos())
                .unwrap_or(u64::MAX)
                .wrapping_shl(n),
        )
        .min(c) // compares afterwards
    };
    println!("{}", backoff_law(bug).unwrap_err());
}

#[test]
fn the_law_finds_the_factor_that_stops_at_u32_max() {
    let bug = |f: Duration, c: Duration, n: u32| f.saturating_mul(2u32.saturating_pow(n)).min(c);
    println!("{}", backoff_law(bug).unwrap_err());
}

#[test]
#[ignore = "all 4 294 967 296 attempts; run in release"]
fn every_attempt_there_is() {
    let b = Backoff::new(Duration::from_millis(100), Duration::from_secs(30)).unwrap();
    let mut last = b.delay(0);
    for n in 0..=u32::MAX {
        let d = b.delay(n);
        assert!(d >= last && d.get() <= Duration::from_secs(30), "{n}");
        last = d;
    }
}

fn law_of_one_make(get: impl Fn(&AtomicU32) + Send + Sync) -> u32 {
    let made = AtomicU32::new(0);
    let gate = Barrier::new(4);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                gate.wait();
                get(&made);
            });
        }
    });
    made.load(Ordering::SeqCst)
}
fn slow(made: &AtomicU32) -> u32 {
    thread::sleep(Duration::from_millis(5));
    made.fetch_add(1, Ordering::SeqCst)
}

#[test]
fn four_threads_that_want_one_thing_make_it_once() {
    for _ in 0..50 {
        let map = OnceMap::new();
        assert_eq!(
            law_of_one_make(|made| drop(map.get_or_insert_with("k", || slow(made)))),
            1
        );
    }
}

#[test]
fn a_check_only_outside_the_lock_makes_it_again() {
    let map = Mutex::new(std::collections::HashMap::new());
    let made = law_of_one_make(|made| {
        if map.lock().unwrap().get("k").is_none() {
            let v = slow(made);
            map.lock().unwrap().insert("k", v);
        }
    });
    assert!(made > 1);
}

#[test]
fn a_failed_make_leaves_the_key_free_and_other_keys_go_on() {
    let map = OnceMap::new();
    assert!(
        map.get_or_try_insert_with("k", || Err::<u32, _>("no"))
            .is_err()
    );
    assert_eq!(
        map.get_or_insert_with("k", || map.get_or_insert_with("other", || 7).0)
            .0,
        7
    );
}

#[test]
fn after_a_panic_the_lock_still_works_and_nothing_ran() {
    let l = Arc::new(EventLock::new(0));
    let calls = Arc::new(AtomicU32::new(0));
    let (l2, c2) = (Arc::clone(&l), Arc::clone(&calls));
    let listener = Listener::new(move |_, (): &()| {
        c2.fetch_add(1, Ordering::SeqCst);
    });
    let r = thread::spawn(move || {
        let mut key = LockKey::take().unwrap();
        l2.with(&mut key, |n, after| {
            *n = 1;
            after.notify(&listener, ());
            panic!("planted")
        })
    })
    .join();
    assert!(r.is_err());
    let mut key = LockKey::take().unwrap();
    assert!(LockKey::take().is_none());
    assert_eq!(
        (l.with(&mut key, |n, _| *n), calls.load(Ordering::SeqCst)),
        (1, 0)
    );
}

#[test]
fn a_value_whose_drop_wants_the_lock_is_dropped_after_it() {
    struct Nosy(Arc<EventLock<Option<u8>>>, mpsc::Sender<bool>);
    impl Drop for Nosy {
        fn drop(&mut self) {
            // A drop has no key to ask with, so look at the lock from another thread.
            let l = Arc::clone(&self.0);
            let free = thread::spawn(move || {
                let (tx, rx) = mpsc::channel();
                thread::spawn(move || {
                    l.with(&mut LockKey::take().unwrap(), |_, _| ());
                    let _sent = tx.send(());
                });
                rx.recv_timeout(Duration::from_millis(300)).is_ok()
            })
            .join()
            .unwrap();
            let _sent = self.1.send(free);
        }
    }
    let l = Arc::new(EventLock::new(None));
    let (tx, rx) = mpsc::channel();
    let mut key = LockKey::take().unwrap();
    let (a, b) = (Nosy(Arc::clone(&l), tx.clone()), Nosy(Arc::clone(&l), tx));
    l.with(&mut key, |_, after| after.drop_later(a));
    assert!(rx.recv().unwrap(), "clean: the lock was free");
    l.with(&mut key, |_, _| drop(b));
    assert!(
        !rx.recv().unwrap(),
        "hit: a drop inside runs under the lock; the type does not stop it"
    );
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Answer,
    SkipIt,
    Panic,
    Stop,
}

/// Runs one worker over `steps` and gives what each waiter saw.
fn run<R: Send + 'static>(
    steps: Vec<Step>,
    pair: Pair<R>,
    answer: fn(R),
) -> Vec<Result<u8, NoAnswer>> {
    let (tx, rx) = mpsc::channel::<(Step, R)>();
    let mut waits = Vec::new();
    for s in steps {
        let (r, w) = pair();
        tx.send((s, r)).unwrap();
        waits.push(w);
    }
    drop(tx);
    drop(
        thread::Builder::new()
            .spawn(move || {
                for (step, r) in rx {
                    match step {
                        Step::Answer => answer(r),
                        Step::SkipIt => {}
                        Step::Panic => std::panic::resume_unwind(Box::new("planted")),
                        Step::Stop => return,
                    }
                }
            })
            .unwrap()
            .join(),
    );
    waits.into_iter().map(|w| w()).collect()
}

type Pair<R> = fn() -> (R, Box<dyn FnOnce() -> Result<u8, NoAnswer>>);

fn reply_law<R: Send + 'static>(cases: u32, pair: Pair<R>, answer: fn(R)) -> Result<(), String> {
    let step = prop_oneof![4 => Just(Step::Answer), 1 => Just(Step::SkipIt), 1 => Just(Step::Panic), 1 => Just(Step::Stop)];
    let mut runner = TestRunner::new(ProptestConfig {
        cases,
        failure_persistence: None,
        ..Default::default()
    });
    runner
        .run(&proptest::collection::vec(step, 0..12), |steps| {
            let seen = run(steps.clone(), pair, answer);
            prop_assert!(
                !seen.contains(&Err(NoAnswer::StillHeld)),
                "{steps:?} -> {seen:?}"
            );
            let answered = steps
                .iter()
                .take_while(|s| matches!(s, Step::Answer | Step::SkipIt))
                .filter(|s| matches!(s, Step::Answer))
                .count();
            prop_assert_eq!(seen.iter().filter(|r| r.is_ok()).count(), answered);
            Ok::<(), TestCaseError>(())
        })
        .map_err(|e| e.to_string())
}

#[test]
fn every_waiter_hears_something_on_every_way_out() {
    reply_law::<Reply<u8>>(
        2_000,
        || {
            let (r, w) = reply();
            (r, Box::new(move || w.wait(Duration::from_secs(5))))
        },
        |r| r.answer(1),
    )
    .unwrap();
}

#[test]
fn the_law_finds_a_reply_without_a_drop() {
    type Cell = Arc<(Mutex<Option<u8>>, Condvar)>;
    let e = reply_law::<Cell>(
        200,
        || {
            let c = Cell::default();
            (
                Arc::clone(&c),
                Box::new(move || {
                    let (v, t) = c
                        .1
                        .wait_timeout_while(c.0.lock().unwrap(), Duration::from_millis(20), |v| {
                            v.is_none()
                        })
                        .unwrap();
                    if t.timed_out() {
                        Err(NoAnswer::StillHeld)
                    } else {
                        Ok(v.unwrap())
                    }
                }),
            )
        },
        |c| {
            *c.0.lock().unwrap() = Some(1);
            c.1.notify_all();
        },
    )
    .unwrap_err();
    println!("{e}");
}

#[test]
fn a_file_that_was_not_published_leaves_nothing_and_a_marker_comes_last() {
    let dir = std::env::temp_dir().join(format!("fc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("data"), "old").unwrap();
    let mut f = Staged::create(&dir.join("data")).unwrap();
    f.write_all(b"half").unwrap();
    drop(f.sync().unwrap());
    assert_eq!(std::fs::read(dir.join("data")).unwrap(), b"old");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    let mut f = Staged::create(&dir.join("data")).unwrap();
    f.write_all(b"new").unwrap();
    let p = f.sync().unwrap().publish().unwrap();
    write_marker(&dir.join("CURRENT"), &p).unwrap();
    assert_eq!(std::fs::read(dir.join("data")).unwrap(), b"new");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}
